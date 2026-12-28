# Journal des modifications

Toute modification notable du projet est consignée ici, par ordre chronologique
décroissant. Le format suit la méthode [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/),
et le projet suit le versionnage sémantique.

## [0.1.0] — 2026-11-12

Première version complète du projet : un clone de dwm pour Wayland, écrit en
Rust avec Smithay, structuré en deux crates et livré avec sa documentation de
conception.

### Ajouté

- **Documentation de conception** (`docs/`) : cinq documents couvrant la
  spécification fonctionnelle, la recherche documentaire, les contraintes
  techniques, l'architecture et la planification, plus un index de lecture.
- **Crate `rwdwm-core`** : le noyau pur, sans dépendance ni E/S — modèle dwm
  (moniteurs, clients, tags, pile de focus), dispositions (tuile, monocle,
  flottant), règles, barre (dessin compris), police bitmap embarquée.
- **Crate `rwdwm`** : le compositeur Smithay — protocoles Wayland
  (`xdg-shell`, `wlr-layer-shell`, `xdg-decoration`, `xdg-activation`,
  presse-papiers, `wlr-data-control`, `linux-dmabuf`, `viewporter`,
  `cursor-shape`, `xdg-output`), gestion des entrées (clavier, souris,
  raccourcis), rendu, et trois backends : `headless`, `winit`, `udev`.
- **Trois backends** sélectionnables par *features* Cargo :
  `headless` (test, rendu logiciel Pixman), `winit` (fenêtre imbriquée),
  `udev` (DRM/KMS, libinput, libseat).
- **Suite de tests** : 138 tests (86 noyau, 11 unitaires du compositeur,
  37 d'intégration avec de vrais clients Wayland, 4 du binaire), exécutés
  par le backend `headless`.
- **Outils** : `tools/recette.sh` (recipe de validation sur une vraie
  machine), `tools/gen_font.py` et `tools/optimize_png.py`.
- **Licence** MIT et reconnaissances des œuvres réutilisées (dwm, dwl, Spleen).

### Non vérifié

- Les backends `winit` et `udev` **compilent mais n'ont jamais été ni liés
  ni exécutés** : l'environnement de réalisation n'avait ni GPU, ni écran, ni
  siège, ni les bibliothèques système correspondantes.
- Le projet n'a **jamais été compilé contre le registre crates.io** : les
  dépendances provenaient d'un miroir local ; le premier `cargo build` sur une
  machine normale reste à faire.
- Glisser-déposer, échanges de presse-papiers et import `dmabuf` ne sont pas
  couverts par les tests.

### Sous-projet

- `README.md` réécrit en point d'entrée complet : fonctionnalités, compilation,
  utilisation, raccourcis, configuration, test, architecture, état d'avancement.
