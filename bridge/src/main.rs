use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const DEFAULT_BIND: &str = "127.0.0.1:47890";
const DEFAULT_SHELL_DIR: &str = "/usr/share/far-shell";
const MAX_BODY_BYTES: usize = 64 * 1024;

#[derive(Clone)]
struct AppState {
    shell_index: PathBuf,
    token: String,
    lock_hash_file: PathBuf,
    lock_salt: Arc<Mutex<Option<(String, String)>>>,
}

fn main() {
    let bind_addr = env::var("FAR_BRIDGE_BIND").unwrap_or_else(|_| DEFAULT_BIND.to_string());
    let shell_dir = env::var("FAR_SHELL_DIR").unwrap_or_else(|_| DEFAULT_SHELL_DIR.to_string());
    let shell_index = Path::new(&shell_dir).join("index.html");

    let token = env::var("FAR_BRIDGE_TOKEN")
        .ok()
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(generate_random_hex_token);

    let runtime_dir = env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string());
    let lock_hash_file = Path::new(&runtime_dir).join("far-session.lockhash");

    let initial_lock = load_lock_hash(&lock_hash_file);
    let state = AppState {
        shell_index,
        token,
        lock_hash_file,
        lock_salt: Arc::new(Mutex::new(initial_lock)),
    };

    let listener = TcpListener::bind(&bind_addr)
        .unwrap_or_else(|e| panic!("Impossible d'écouter sur {}: {}", bind_addr, e));
    eprintln!("far-bridge actif sur http://{}", bind_addr);

    for stream_res in listener.incoming() {
        match stream_res {
            Ok(stream) => {
                let st = state.clone();
                thread::spawn(move || {
                    let _ = handle_client(stream, &st);
                });
            }
            Err(err) => {
                eprintln!("Erreur accept TCP : {}", err);
            }
        }
    }
}

fn handle_client(mut stream: TcpStream, state: &AppState) -> std::io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));

    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(());
    }

    let parts: Vec<&str> = request_line.trim_end().split_whitespace().collect();
    if parts.len() < 2 {
        return write_json(&mut stream, 400, r#"{"ok":false,"error":"Requête invalide"}"#);
    }
    let method = parts[0];
    let raw_target = parts[1];
    let path = raw_target.split('?').next().unwrap_or("/");

    let mut content_length: usize = 0;
    let mut auth_header = String::new();
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line)?;
        if n == 0 || line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim();
            if key == "content-length" {
                content_length = val.parse::<usize>().unwrap_or(0);
            } else if key == "authorization" {
                auth_header = val.to_string();
            }
        }
    }

    if content_length > MAX_BODY_BYTES {
        return write_json(&mut stream, 413, r#"{"ok":false,"error":"Corps trop volumineux"}"#);
    }

    let mut body_buf = vec![0u8; content_length];
    if content_length > 0 {
        reader.read_exact(&mut body_buf)?;
    }
    let body = String::from_utf8_lossy(&body_buf).to_string();

    if method == "GET" && path == "/health" {
        return write_json(&mut stream, 200, r#"{"ok":true,"service":"far-bridge"}"#);
    }

    if method == "GET" && (path == "/" || path == "/index.html") {
        return serve_shell(&mut stream, state);
    }

    if method == "GET" && path == "/favicon.ico" {
        return write_http_response(&mut stream, 204, "image/x-icon", &[]);
    }

    if !path.starts_with("/api/") {
        return write_json(&mut stream, 404, r#"{"ok":false,"error":"Route inconnue"}"#);
    }

    // Toutes les routes /api/* exigent le jeton généré pour cette session locale.
    let expected = format!("Bearer {}", state.token);
    if !constant_time_eq(auth_header.as_bytes(), expected.as_bytes()) {
        return write_json(&mut stream, 401, r#"{"ok":false,"error":"Jeton de session invalide"}"#);
    }

    match (method, path) {
        ("GET", "/api/system/info") => {
            let json = collect_system_info();
            write_json(&mut stream, 200, &json)
        }
        ("POST", "/api/power/poweroff") => {
            let res = trigger_power("poweroff");
            write_power_result(&mut stream, res, "Extinction lancée")
        }
        ("POST", "/api/power/reboot") => {
            let res = trigger_power("reboot");
            write_power_result(&mut stream, res, "Redémarrage lancé")
        }
        ("GET", "/api/display/outputs") => {
            let json = query_wlr_randr();
            write_json(&mut stream, 200, &json)
        }
        ("POST", "/api/display/mode") => {
            let res = apply_display_mode(&body);
            match res {
                Ok(msg) => write_json(
                    &mut stream,
                    200,
                    &format!(r#"{{"ok":true,"message":"{}"}}"#, json_escape(&msg)),
                ),
                Err(err) => write_json(
                    &mut stream,
                    400,
                    &format!(r#"{{"ok":false,"error":"{}"}}"#, json_escape(&err)),
                ),
            }
        }
        ("GET", "/api/audio/status") => {
            let json = query_audio_status();
            write_json(&mut stream, 200, &json)
        }
        ("POST", "/api/audio/volume") => match apply_audio_settings(&body) {
            Ok(()) => write_json(&mut stream, 200, r#"{"ok":true}"#),
            Err(err) => write_json(
                &mut stream,
                400,
                &format!(r#"{{"ok":false,"error":"{}"}}"#, json_escape(&err)),
            ),
        },
        ("GET", "/api/network/status") => {
            let json = query_network_status();
            write_json(&mut stream, 200, &json)
        }
        ("POST", "/api/network/wifi") => match toggle_wifi(&body) {
            Ok(enabled) => write_json(&mut stream, 200, &format!(r#"{{"ok":true,"enabled":{}}}"#, enabled)),
            Err(err) => write_json(
                &mut stream,
                400,
                &format!(r#"{{"ok":false,"error":"{}"}}"#, json_escape(&err)),
            ),
        },
        ("GET", "/api/session/lock-status") => {
            let has_pw = state.lock_salt.lock().map(|g| g.is_some()).unwrap_or(false);
            write_json(
                &mut stream,
                200,
                &format!(r#"{{"ok":true,"hasPassword":{},"liveDemo":true}}"#, has_pw),
            )
        }
        ("POST", "/api/session/set-password") => {
            let new_pw = json_get_string(&body, "password").unwrap_or_default();
            if new_pw.is_empty() {
                if let Ok(mut g) = state.lock_salt.lock() {
                    *g = None;
                }
                let _ = fs::remove_file(&state.lock_hash_file);
                return write_json(&mut stream, 200, r#"{"ok":true,"hasPassword":false}"#);
            }
            if new_pw.len() < 3 || new_pw.len() > 128 {
                return write_json(
                    &mut stream,
                    400,
                    r#"{"ok":false,"error":"Le mot de passe doit contenir entre 3 et 128 caractères"}"#,
                );
            }
            let salt = generate_random_hex_token();
            let digest = hash_with_salt(&salt, &new_pw);
            save_lock_hash(&state.lock_hash_file, &salt, &digest);
            if let Ok(mut g) = state.lock_salt.lock() {
                *g = Some((salt, digest));
            }
            write_json(&mut stream, 200, r#"{"ok":true,"hasPassword":true}"#)
        }
        ("POST", "/api/session/verify-password") => {
            let candidate = json_get_string(&body, "password").unwrap_or_default();
            let guard = state.lock_salt.lock().ok();
            let valid = match guard.as_deref() {
                Some(Some((salt, expected_digest))) => {
                    let digest = hash_with_salt(salt, &candidate);
                    constant_time_eq(digest.as_bytes(), expected_digest.as_bytes())
                }
                _ => true,
            };
            write_json(&mut stream, 200, &format!(r#"{{"ok":true,"valid":{}}}"#, valid))
        }
        _ => write_json(&mut stream, 404, r#"{"ok":false,"error":"Endpoint introuvable"}"#),
    }
}

fn serve_shell(stream: &mut TcpStream, state: &AppState) -> std::io::Result<()> {
    let html = match fs::read_to_string(&state.shell_index) {
        Ok(content) => content,
        Err(err) => {
            let msg = format!("Shell introuvable ({}): {}", state.shell_index.display(), err);
            return write_http_response(stream, 500, "text/plain; charset=utf-8", msg.as_bytes());
        }
    };

    let sys_info_json = collect_system_info();
    let injection = format!(
        "<script>window.__FAR_BRIDGE_TOKEN__=\"{}\";window.__FAR_SYSTEM_INFO__={};</script>\n</head>",
        json_escape(&state.token),
        sys_info_json
    );
    let injected = if html.contains("</head>") {
        html.replacen("</head>", &injection, 1)
    } else {
        format!(
            "<script>window.__FAR_BRIDGE_TOKEN__=\"{}\";window.__FAR_SYSTEM_INFO__={};</script>\n{}",
            json_escape(&state.token),
            sys_info_json,
            html
        )
    };
    write_http_response(stream, 200, "text/html; charset=utf-8", injected.as_bytes())
}

fn write_json(stream: &mut TcpStream, status: u16, json: &str) -> std::io::Result<()> {
    write_http_response(stream, status, "application/json; charset=utf-8", json.as_bytes())
}

fn write_http_response(stream: &mut TcpStream, status: u16, content_type: &str, body: &[u8]) -> std::io::Result<()> {
    let reason = match status {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        404 => "Not Found",
        413 => "Payload Too Large",
        _ => "Internal Server Error",
    };
    let header = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        status,
        reason,
        content_type,
        body.len()
    );
    stream.write_all(header.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}

fn write_power_result(stream: &mut TcpStream, res: Result<(), String>, msg: &str) -> std::io::Result<()> {
    match res {
        Ok(()) => write_json(
            stream,
            200,
            &format!(r#"{{"ok":true,"message":"{}"}}"#, json_escape(msg)),
        ),
        Err(err) => write_json(
            stream,
            500,
            &format!(r#"{{"ok":false,"error":"{}"}}"#, json_escape(&err)),
        ),
    }
}

fn trigger_power(action: &str) -> Result<(), String> {
    let action_owned = action.to_string();
    // Laisse le temps à la réponse HTTP d'arriver au navigateur avant coupure de session.
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(350));
        let direct = Command::new("/usr/bin/systemctl")
            .arg(&action_owned)
            .status();
        let ok = direct.map(|s| s.success()).unwrap_or(false);
        if !ok {
            let _ = Command::new("/usr/bin/sudo")
                .args(["-n", "/usr/bin/systemctl", &action_owned])
                .status();
        }
    });
    Ok(())
}

fn collect_system_info() -> String {
    let user = env::var("USER").unwrap_or_else(|_| "far".to_string());
    let home = env::var("HOME").unwrap_or_else(|_| format!("/home/{}", user));
    let hostname = fs::read_to_string("/etc/hostname")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "faros".to_string());
    let kernel = run_cmd_stdout("uname", &["-r"]).unwrap_or_else(|| "Arch Linux".to_string());
    let arch = run_cmd_stdout("uname", &["-m"]).unwrap_or_else(|| "x86_64".to_string());
    let uptime = run_cmd_stdout("uptime", &["-p"]).unwrap_or_else(|| "actif".to_string());

    let (cpu_model, cpu_cores) = parse_cpuinfo();
    let (mem_total_kb, mem_avail_kb) = parse_meminfo();
    let total_gb = (mem_total_kb as f64) / (1024.0 * 1024.0);
    let avail_gb = (mem_avail_kb as f64) / (1024.0 * 1024.0);
    let ram_label = if mem_total_kb > 0 {
        format!("{:.1} Go ({:.1} Go dispo)", total_gb, avail_gb)
    } else {
        "Inconnu".to_string()
    };

    let wayland_display = env::var("WAYLAND_DISPLAY").unwrap_or_default();
    let virt = run_cmd_stdout("systemd-detect-virt", &[]).unwrap_or_else(|| "none".to_string());

    format!(
        r#"{{"ok":true,"realSystem":true,"user":"{}","home":"{}","hostname":"{}","kernel":"{}","arch":"{}","cpu":"{}","cores":{},"ram":"{}","uptime":"{}","waylandDisplay":"{}","virt":"{}"}}"#,
        json_escape(&user),
        json_escape(&home),
        json_escape(&hostname),
        json_escape(kernel.trim()),
        json_escape(arch.trim()),
        json_escape(&cpu_model),
        cpu_cores,
        json_escape(&ram_label),
        json_escape(uptime.trim()),
        json_escape(&wayland_display),
        json_escape(virt.trim()),
    )
}

fn parse_cpuinfo() -> (String, usize) {
    let Ok(txt) = fs::read_to_string("/proc/cpuinfo") else {
        return ("Processeur x86_64".to_string(), 1);
    };
    let mut model = String::new();
    let mut cores = 0usize;
    for line in txt.lines() {
        if line.starts_with("processor") {
            cores += 1;
        } else if model.is_empty() && line.starts_with("model name") {
            if let Some((_, val)) = line.split_once(':') {
                model = val.trim().to_string();
            }
        }
    }
    if model.is_empty() {
        model = "Processeur x86_64".to_string();
    }
    (model, cores.max(1))
}

fn parse_meminfo() -> (u64, u64) {
    let Ok(txt) = fs::read_to_string("/proc/meminfo") else {
        return (0, 0);
    };
    let mut total = 0u64;
    let mut avail = 0u64;
    for line in txt.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total = rest.split_whitespace().next().and_then(|v| v.parse().ok()).unwrap_or(0);
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            avail = rest.split_whitespace().next().and_then(|v| v.parse().ok()).unwrap_or(0);
        }
    }
    (total, avail)
}

fn query_wlr_randr() -> String {
    let Some(out) = run_cmd_stdout("wlr-randr", &[]) else {
        return r#"{"ok":false,"error":"wlr-randr indisponible","outputs":[]}"#.to_string();
    };
    let outputs = parse_wlr_randr_output(&out);
    let mut items = Vec::new();
    for o in outputs {
        let modes_json: Vec<String> = o
            .modes
            .iter()
            .map(|m| format!(r#""{}""#, json_escape(m)))
            .collect();
        items.push(format!(
            r#"{{"name":"{}","current":"{}","scale":{:.2},"modes":[{}]}}"#,
            json_escape(&o.name),
            json_escape(&o.current_mode),
            o.scale,
            modes_json.join(",")
        ));
    }
    format!(r#"{{"ok":true,"outputs":[{}]}}"#, items.join(","))
}

struct WlrOutput {
    name: String,
    current_mode: String,
    scale: f64,
    modes: Vec<String>,
}

fn parse_wlr_randr_output(text: &str) -> Vec<WlrOutput> {
    let mut result = Vec::new();
    let mut cur: Option<WlrOutput> = None;
    let mut in_modes = false;

    for line in text.lines() {
        if !line.starts_with(' ') && !line.starts_with('\t') && !line.trim().is_empty() {
            if let Some(prev) = cur.take() {
                result.push(prev);
            }
            let name = line.split_whitespace().next().unwrap_or("").to_string();
            cur = Some(WlrOutput {
                name,
                current_mode: String::new(),
                scale: 1.0,
                modes: Vec::new(),
            });
            in_modes = false;
            continue;
        }
        let Some(ref mut out) = cur else { continue; };
        let trimmed = line.trim();
        if trimmed == "Modes:" {
            in_modes = true;
            continue;
        }
        if let Some(val) = trimmed.strip_prefix("Scale:") {
            in_modes = false;
            if let Ok(s) = val.trim().parse::<f64>() {
                out.scale = s;
            }
            continue;
        }
        if !line.starts_with("    ") && trimmed.contains(':') {
            in_modes = false;
        }
        if in_modes {
            if let Some(res) = trimmed.split_whitespace().next() {
                if is_valid_mode(res) {
                    if trimmed.contains("(current)") {
                        out.current_mode = res.to_string();
                    }
                    if !out.modes.iter().any(|m| m == res) {
                        out.modes.push(res.to_string());
                    }
                }
            }
        }
    }
    if let Some(last) = cur {
        result.push(last);
    }
    result
}

fn apply_display_mode(body: &str) -> Result<String, String> {
    let output = json_get_string(body, "output").ok_or("Champ output manquant")?;
    if !is_valid_output_name(&output) {
        return Err("Nom de sortie vidéo invalide".to_string());
    }
    let mode = json_get_string(body, "mode");
    let scale = json_get_number(body, "scale");

    let mut args: Vec<String> = vec!["--output".to_string(), output.clone()];
    if let Some(ref m) = mode {
        if !is_valid_mode(m) {
            return Err("Format de résolution invalide (attendu LxH)".to_string());
        }
        args.push("--mode".to_string());
        args.push(m.clone());
    }
    if let Some(sc) = scale {
        if !(0.5..=3.0).contains(&sc) {
            return Err("Facteur d'échelle hors plage (0.5 - 3.0)".to_string());
        }
        args.push("--scale".to_string());
        args.push(format!("{:.2}", sc));
    }

    let status = Command::new("wlr-randr")
        .args(&args)
        .status()
        .map_err(|e| format!("Échec exécution wlr-randr : {}", e))?;
    if status.success() {
        Ok("Configuration d'affichage appliquée".to_string())
    } else {
        Err("wlr-randr a refusé ce mode vidéo".to_string())
    }
}

fn query_audio_status() -> String {
    let Some(out) = run_cmd_stdout("wpctl", &["get-volume", "@DEFAULT_AUDIO_SINK@"]) else {
        return r#"{"ok":false,"volume":68,"muted":false}"#.to_string();
    };
    let mut vol = 68u32;
    for tok in out.split_whitespace() {
        if let Ok(v) = tok.parse::<f64>() {
            vol = (v * 100.0).round().clamp(0.0, 100.0) as u32;
        }
    }
    let muted = out.contains("[MUTED]");
    format!(r#"{{"ok":true,"volume":{},"muted":{}}}"#, vol, muted)
}

fn apply_audio_settings(body: &str) -> Result<(), String> {
    if let Some(vol) = json_get_number(body, "volume") {
        let clamped = vol.round().clamp(0.0, 100.0) / 100.0;
        let status = Command::new("wpctl")
            .args(["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{:.2}", clamped)])
            .status()
            .map_err(|e| format!("wpctl indisponible : {}", e))?;
        if !status.success() {
            return Err("Échec wpctl set-volume".to_string());
        }
    }
    if let Some(muted) = json_get_bool(body, "muted") {
        let flag = if muted { "1" } else { "0" };
        let status = Command::new("wpctl")
            .args(["set-mute", "@DEFAULT_AUDIO_SINK@", flag])
            .status()
            .map_err(|e| format!("wpctl indisponible : {}", e))?;
        if !status.success() {
            return Err("Échec wpctl set-mute".to_string());
        }
    }
    Ok(())
}

fn query_network_status() -> String {
    let radio = run_cmd_stdout("nmcli", &["radio", "wifi"])
        .map(|s| s.trim().eq_ignore_ascii_case("enabled"))
        .unwrap_or(false);
    let active_conn = run_cmd_stdout("nmcli", &["-t", "-f", "NAME,TYPE", "connection", "show", "--active"])
        .and_then(|txt| {
            txt.lines()
                .next()
                .and_then(|l| l.split(':').next())
                .map(|s| s.to_string())
        })
        .unwrap_or_default();
    format!(
        r#"{{"ok":true,"wifiEnabled":{},"activeConnection":"{}"}}"#,
        radio,
        json_escape(&active_conn)
    )
}

fn toggle_wifi(body: &str) -> Result<bool, String> {
    let enabled = json_get_bool(body, "enabled").ok_or("Champ enabled manquant")?;
    let arg = if enabled { "on" } else { "off" };
    let status = Command::new("nmcli")
        .args(["radio", "wifi", arg])
        .status()
        .map_err(|e| format!("nmcli indisponible : {}", e))?;
    if status.success() {
        Ok(enabled)
    } else {
        Err("Impossible de basculer le Wi-Fi via nmcli".to_string())
    }
}

fn run_cmd_stdout(bin: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(bin).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

fn is_valid_output_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
}

fn is_valid_mode(mode: &str) -> bool {
    let Some((w_str, h_str)) = mode.split_once('x') else {
        return false;
    };
    let Ok(w) = w_str.parse::<u32>() else { return false; };
    let Ok(h) = h_str.parse::<u32>() else { return false; };
    (320..=7680).contains(&w) && (240..=4320).contains(&h)
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
    out
}

fn json_get_string(body: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    let idx = body.find(&needle)?;
    let rest = &body[idx + needle.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if !after.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut chars = after[1..].chars();
    while let Some(c) = chars.next() {
        if c == '"' {
            return Some(out);
        }
        if c == '\\' {
            if let Some(esc) = chars.next() {
                match esc {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    other => out.push(other),
                }
            }
        } else {
            out.push(c);
        }
    }
    None
}

fn json_get_number(body: &str, key: &str) -> Option<f64> {
    let needle = format!("\"{}\"", key);
    let idx = body.find(&needle)?;
    let rest = &body[idx + needle.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    let end = after
        .find(|c: char| !c.is_ascii_digit() && c != '.' && c != '-')
        .unwrap_or(after.len());
    after[..end].parse::<f64>().ok()
}

fn json_get_bool(body: &str, key: &str) -> Option<bool> {
    let needle = format!("\"{}\"", key);
    let idx = body.find(&needle)?;
    let rest = &body[idx + needle.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if after.starts_with("true") {
        Some(true)
    } else if after.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn generate_random_hex_token() -> String {
    let mut buf = [0u8; 24];
    if let Ok(mut f) = fs::File::open("/dev/urandom") {
        if f.read_exact(&mut buf).is_ok() {
            return buf.iter().map(|b| format!("{:02x}", b)).collect();
        }
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(1);
    format!("{:032x}", nanos ^ 0x5f3759df_u128)
}

fn save_lock_hash(path: &Path, salt: &str, digest: &str) {
    let content = format!("{}:{}\n", salt, digest);
    if let Ok(mut f) = fs::File::create(path) {
        let _ = f.write_all(content.as_bytes());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
        }
    }
}

fn load_lock_hash(path: &Path) -> Option<(String, String)> {
    let txt = fs::read_to_string(path).ok()?;
    let (salt, digest) = txt.trim().split_once(':')?;
    if salt.is_empty() || digest.is_empty() {
        return None;
    }
    Some((salt.to_string(), digest.to_string()))
}

fn hash_with_salt(salt: &str, password: &str) -> String {
    let mut data = Vec::with_capacity(salt.len() + 1 + password.len());
    data.extend_from_slice(salt.as_bytes());
    data.push(b':');
    data.extend_from_slice(password.as_bytes());
    sha256_hex(&data)
}

// SHA-256 standard (FIPS 180-4) sans dépendance externe
fn sha256_hex(input: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (input.len() as u64) * 8;
    let mut msg = input.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        let add = [a, b, c, d, e, f, g, hh];
        for i in 0..8 {
            h[i] = h[i].wrapping_add(add[i]);
        }
    }
    h.iter().map(|v| format!("{:08x}", v)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sha256_empty() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn test_parse_wlr_randr() {
        let sample = "\
Virtual-1 \"Red Hat, Inc. QEMU Monitor\"
  Enabled: yes
  Modes:
    1920x1080 px, 60.000000 Hz
    1440x900 px, 60.000000 Hz (current)
    1280x800 px, 60.000000 Hz
  Scale: 1.000000
";
        let outs = parse_wlr_randr_output(sample);
        assert_eq!(outs.len(), 1);
        assert_eq!(outs[0].name, "Virtual-1");
        assert_eq!(outs[0].current_mode, "1440x900");
        assert_eq!(outs[0].modes, vec!["1920x1080", "1440x900", "1280x800"]);
        assert!((outs[0].scale - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_validation() {
        assert!(is_valid_mode("1440x900"));
        assert!(!is_valid_mode("1440x900;rm -rf /"));
        assert!(is_valid_output_name("Virtual-1"));
        assert!(!is_valid_output_name("../bad"));
    }
}
