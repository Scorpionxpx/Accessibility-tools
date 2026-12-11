# Suivi du projet Accessibility-tools

Journal des conversations et decisions sur le projet.

## Objectif

Application Windows en Rust pour personnes agees : un ecran plein ecran avec de gros boutons configurables (ouvrir une appli, eteindre l'ordinateur, etc.) et un bouton pour revenir au bureau Windows classique.

## Decisions techniques

- Mode kiosque (plein ecran, sans bordure) plutot que remplacement reel de `explorer.exe` : le bureau Windows reste disponible dessous, plus sur en cas de bug.
- Interface : `eframe` / `egui` 0.29.
- Configuration : `config.toml` (serde + toml).
- Actions disponibles : `launch`, `url`, `shutdown`, `restart`, `exit`.
- Le bouton "Bureau Windows" utilise l'action `exit` (ferme l'appli).
- Fond d'ecran : lecture du fond Windows actuel (`%APPDATA%\Microsoft\Windows\Themes\TranscodedWallpaper`), ou chemin personnalise via `wallpaper` dans `config.toml`.
- Icones : SVG integrees (`web`, `notepad`, `photo`, `power`, `restart`, `home`, `folder`), ou chemin vers un PNG/SVG perso.

## Historique

### 2026-12-11

- Recherche de projets similaires sur GitHub (shells Windows en Rust : WinRust, frostwin, shellman, halcyon). Aucun projet "gros boutons pour seniors" trouve.
- Premier squelette pousse (commit `8ecbbe5`) : grille de gros boutons, actions configurables.
- Explications d'utilisation : installation de Rust, `cargo run --release`, configuration, demarrage automatique via `shell:startup`.
- Probleme rencontre : `cargo` introuvable dans le terminal Developer PowerShell. Cause : PATH. Solution : `$env:Path += ";$env:USERPROFILE\.cargo\bin"` ou rouvrir le terminal. Cargo 1.100.1 confirme installe.
- Version "jolie" poussee (commit `2c3b4d7`) : fond d'ecran Windows, boutons arrondis avec ombre, icones SVG, boutons Photos et Redemarrer.

## A faire / idees

- [ ] Verifier que la version "jolie" compile et s'affiche correctement.
- [ ] Code PIN ou clic long sur le bouton "Bureau Windows".
- [ ] Confirmation avant "Eteindre" / "Redemarrer".
- [ ] Lancement automatique au demarrage de Windows.
- [ ] Mode edition protege pour configurer les boutons sans modifier le TOML.
- [ ] Extraction automatique des icones des applications.
- [ ] Horloge / date en grand sur l'ecran d'accueil.
