# Design System — Far OS 1.0 « Harmattan »

Tous les jetons ci-dessous sont extraits directement des variables CSS et règles de style définies dans [prototype/far_os_1_0_harmattan.html](../prototype/far_os_1_0_harmattan.html).

## 1. Typographie

```css
--font-sans: "Plus Jakarta Sans", -apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", system-ui, sans-serif;
--font-display: "Plus Jakarta Sans", -apple-system, BlinkMacSystemFont, "SF Pro Display", "Segoe UI", system-ui, sans-serif;
--font-mono: "JetBrains Mono", "SF Mono", "Fira Code", "Cascadia Code", ui-monospace, monospace;
```

- Chargement optionnel de `Plus Jakarta Sans` (graisses `400;500;600;700`) uniquement lorsque `navigator.onLine` est vrai, avec repli système silencieux en cas d'indisponibilité réseau.

## 2. Palette de couleurs

### Thème sombre — « Mer d'Encre & Basalte Maritime » (`:root` / `data-theme="dark"`)

| Jeton | Valeur | Rôle |
| --- | --- | --- |
| `--bg-surface` | `#0a121a` | Fond principal des surfaces |
| `--bg-elevated` | `#0f1b26` | Surfaces de fenêtres et cartes |
| `--bg-subtle` | `#152433` | Fonds secondaires / entêtes |
| `--bg-hover` | `rgba(190, 218, 242, 0.065)` | Survol interactif |
| `--bg-active` | `rgba(190, 218, 242, 0.12)` | État actif / sélectionné |
| `--bg-input` | `#070e15` | Champs de saisie |
| `--glass-bar` | `rgba(7, 14, 21, 0.82)` | Barre de menu supérieure |
| `--glass-dock` | `rgba(10, 19, 28, 0.78)` | Dock inférieur |
| `--glass-sidebar` | `rgba(12, 22, 32, 0.88)` | Barres latérales (Fichiers, Paramètres) |
| `--glass-panel` | `rgba(13, 24, 35, 0.90)` | Menus, popovers et modales |
| `--glass-blur` | `blur(22px) saturate(135%)` | Flou d'arrière-plan (`off` -> `none`) |
| `--text-primary` | `#e6eef5` | Texte principal |
| `--text-secondary` | `#8ea5ba` | Texte secondaire |
| `--text-muted` | `#597086` | Texte discret / indications |
| `--border-subtle` | `rgba(168, 200, 228, 0.10)` | Bordures fines |
| `--border-strong` | `rgba(168, 200, 228, 0.18)` | Bordures marquées |
| `--border-specular` | `rgba(226, 240, 255, 0.16)` | Reflet spéculaire supérieur |
| `--danger` | `#e15a53` | État critique / fermeture |
| `--danger-soft` | `rgba(225, 90, 83, 0.18)` | Fond critique discret |
| `--success` | `#2dd4bf` | Succès / validation |
| `--warning` | `#f0b429` | Avertissement |
| `--term-bg` | `#060d14` | Fond du terminal |
| `--term-fg` | `#e2ecf4` | Texte du terminal |
| `--term-prompt` | `var(--accent)` | Invite du terminal |
| `--term-path` | `#68a9dc` | Chemins dans le terminal |
| `--term-dir` | `#68a9dc` | Dossiers dans le terminal |
| `--term-exec` | `#2dd4bf` | Exécutables / succès terminal |
| `--term-err` | `#f07169` | Erreurs terminal |

### Thème clair — « Brume Marine & Pierre de Phare » (`[data-theme="light"]`)

| Jeton | Valeur |
| --- | --- |
| `--bg-surface` | `#ecf1f4` |
| `--bg-elevated` | `#f8fbfc` |
| `--bg-subtle` | `#dfe7ed` |
| `--bg-hover` | `rgba(14, 32, 48, 0.055)` |
| `--bg-active` | `rgba(14, 32, 48, 0.10)` |
| `--bg-input` | `#ffffff` |
| `--glass-bar` | `rgba(241, 246, 249, 0.84)` |
| `--glass-dock` | `rgba(244, 248, 250, 0.80)` |
| `--glass-sidebar` | `rgba(227, 235, 241, 0.88)` |
| `--glass-panel` | `rgba(246, 250, 252, 0.92)` |
| `--text-primary` | `#0f1f2e` |
| `--text-secondary` | `#475d72` |
| `--text-muted` | `#768c9f` |
| `--border-subtle` | `rgba(16, 36, 54, 0.095)` |
| `--border-strong` | `rgba(16, 36, 54, 0.17)` |
| `--border-specular` | `rgba(255, 255, 255, 0.82)` |

### 5 couleurs d'accent maritimes (`data-accent`)

| Accent | Mode sombre (`--accent` / `--accent-hover` / `--accent-fg`) | Mode clair (`--accent` / `--accent-hover` / `--accent-fg`) |
| --- | --- | --- |
| `beacon` (défaut) | `#f0b429` / `#f7c348` / `#0b141e` | `#b47808` / `#9a6405` / `#ffffff` |
| `lagoon` | `#2dd4bf` / `#4ae2cf` / `#06211e` | `#0f766e` / `#0d635c` / `#ffffff` |
| `cobalt` | `#4f95ff` / `#6aa6ff` / `#ffffff` | `#1d4ed8` / `#1e40af` / `#ffffff` |
| `signal` | `#f06961` / `#f57e77` / `#ffffff` | `#c8372f` / `#b22e27` / `#ffffff` |
| `moonlight` | `#94a8c0` / `#a8bad0` / `#0b141e` | `#3f5268` / `#314255` / `#ffffff` |

## 3. Rayons et métriques

| Jeton / sélecteur | Valeur | Usage |
| --- | --- | --- |
| `--menubar-h` | `28px` | Hauteur de la barre de menu |
| `--dock-scale` | `1` | Échelle du dock (`data-dock-size` modulable) |
| `--radius-win` | `10px` | Fenêtres standard |
| `--radius-panel` | `13px` | Panneaux système / lanceur / dialogues |
| `--radius-menu` | `8px` | Menus déroulants / menu contextuel |
| `--radius-card` | `8px` | Cartes internes |
| `--radius-btn` | `5px` | Boutons standard |
| `--radius-pill` | `999px` | Pastilles et indicateurs pilule |
| `.win-terminal` | `7px` | Fenêtre Terminal (entête `34px`) |
| `.win-calc` | `15px` | Fenêtre Calculatrice |
| `.win-ctrl-btn` | `24px x 20px`, `4px` | Boutons Minimiser / Maximiser / Fermer |
| `#dock` | `16px` | Conteneur dock inférieur |

## 4. Ombres

- **Thème sombre** :
  - `--shadow-win-active`: `0 28px 72px rgba(2, 8, 15, 0.68), 0 6px 18px rgba(2, 8, 15, 0.42), 0 0 0 1px rgba(180, 212, 240, 0.14)`
  - `--shadow-win-inactive`: `0 10px 26px rgba(2, 8, 15, 0.36), 0 0 0 1px rgba(180, 212, 240, 0.07)`
  - `--shadow-panel`: `0 20px 52px rgba(2, 8, 15, 0.62), 0 3px 10px rgba(2, 8, 15, 0.36), 0 0 0 1px rgba(180, 212, 240, 0.12)`
  - `--shadow-dock`: `0 14px 36px rgba(2, 8, 15, 0.52), 0 0 0 1px rgba(180, 212, 240, 0.12)`
- **Thème clair** :
  - `--shadow-win-active`: `0 24px 58px rgba(10, 24, 38, 0.22), 0 5px 14px rgba(10, 24, 38, 0.11), 0 0 0 1px rgba(16, 36, 54, 0.11)`
  - `--shadow-win-inactive`: `0 7px 20px rgba(10, 24, 38, 0.10), 0 0 0 1px rgba(16, 36, 54, 0.07)`
  - `--shadow-panel`: `0 18px 44px rgba(10, 24, 38, 0.18), 0 2px 8px rgba(10, 24, 38, 0.08), 0 0 0 1px rgba(16, 36, 54, 0.10)`
  - `--shadow-dock`: `0 12px 32px rgba(10, 24, 38, 0.16), 0 0 0 1px rgba(16, 36, 54, 0.10)`

## 5. Durées d'animation et transitions

| Élément | Transition / Animation | Courbe |
| --- | --- | --- |
| Fenêtre (`.os-window`) | `box-shadow 160ms ease, opacity 170ms ease, transform 190ms cubic-bezier(0.2, 0.85, 0.3, 1)` | `cubic-bezier(0.2, 0.85, 0.3, 1)` |
| Dock (`#dock`) | `transform 240ms cubic-bezier(0.2, 0.85, 0.3, 1), opacity 200ms ease` | `cubic-bezier(0.2, 0.85, 0.3, 1)` |
| Icône du dock | `transform 150ms cubic-bezier(0.2, 0.9, 0.3, 1.15), filter 120ms ease` | Ressort léger (`1.15`) |
| Menu système / lanceur (`menuPop`) | `110ms` à `130ms` (`translateY(-4px) scale(0.975)` -> normal) | `cubic-bezier(0.2, 0.9, 0.3, 1)` |
| Contrôles / survols interactifs | `70ms` à `110ms` | `ease` |
| Aperçu d'aimantation (snap) | `110ms` (`opacity`, `left`, `top`, `width`, `height`) | `ease` |
| Écran de verrouillage (`#lockscreen`) | `280ms` (`opacity`) | `ease` |
| Barre de menu (`#menubar`) | `120ms` (`opacity`) | `linear` |
