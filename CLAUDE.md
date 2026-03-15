# PiouPiou — CLAUDE.md

## Projet
Shmup (shoot'em up) 2D en Rust, 4 niveaux, fenêtre fixe 1280x720.
- **Langage** : Rust 2024 edition
- **Framework** : Macroquad 0.4.14 (rendu + audio)
- **Build** : `cargo run` pour lancer, `cargo build --release` pour distribuer

## Structure des sources (`src/`)
```
main.rs               — entry point, déclaration des modules, game loop
game.rs               — contrôleur principal, orchestration des états
game_state.rs         — enum GameState
config.rs             — configuration fenêtre
utils.rs              — rect_hit() collision AABB, draw_loading()
icon.rs               — données RGBA de l'icône embarquée (ne pas modifier)

main_title.rs         — écran titre + menu
game_over.rs          — écran game over
victory.rs            — écran shop (entre les niveaux)
congratulations.rs    — écran fin de jeu
credits.rs            — écran crédits

playing/
  playing.rs          — boucle de jeu principale
  player.rs           — entité joueur, contrôles, armes
  proto_player.rs     — données joueur sérialisables (transfert entre scènes)
  background.rs       — système de parallaxe
  layer.rs            — layer parallaxe individuelle
  enemy_manager.rs    — spawn des vagues, gestion des ennemis
  bullet_manager.rs   — gestion des bullets (joueur, ennemi, roquettes)
  boom.rs             — animation explosion
  enemy/
    master_enemy.rs   — trait MasterEnemy
    stupid.rs         — ennemi kamikaze simple
    basic.rs          — ennemi tireur
    drunk.rs          — ennemi sinusoïdal + ciblage
    tanker.rs         — ennemi lourd, tir radial 6 directions
  bullet/
    master_bullet.rs  — trait MasterBullet
    proto_bullet.rs   — données bullet + enum BulletType
    player_bullet.rs  — bullet joueur
    enemy_bullet.rs   — bullet ennemi standard
    big_bullet.rs     — bullet lourde (Basic enemy)
    massive_bullet.rs — bullet massive (Tanker enemy)
    roket_bullet.rs   — roquette guidée (2 phases : lancement + guidage)
  drop/
    master_drop.rs    — trait MasterDrop
    gold_drop.rs      — drop or (valeur 20)
    silver_drop.rs    — drop argent

levels/
  level.rs            — struct Level
  wave.rs             — struct Wave
  spawn_event.rs      — struct SpawnEvent
  preset.rs           — formations prédéfinies d'ennemis (30+ presets)
  level_forest.rs     — niveau 1
  level_desert.rs     — niveau 2
  level_skies.rs      — niveau 3
  level_moon.rs       — niveau 4

shop/
  master_shop_element.rs — trait MasterShopElement
  life_shop.rs           — achat vie (coût 100)
  shoot_speed_shop.rs    — cadence de tir (coût scalable)
  shoot_level_shop.rs    — niveau de dispersion des bullets
  mouve_speed_shop.rs    — vitesse de déplacement
  roket_shop.rs          — niveau de roquettes
```

## Patterns architecturaux
- **State machine** : `GameState` enum, `Game` struct tient une instance optionnelle de chaque scène
- **Trait polymorphism** : `MasterEnemy`, `MasterBullet`, `MasterDrop`, `MasterShopElement` stockés en `Vec<Box<dyn Trait>>`
- **Proto pattern** : `ProtoPlayer` et `ProtoBullet` sont des structs de données pures pour le transfert entre scènes/systèmes
- **Manager pattern** : `EnemyManager` et `BulletManager` possèdent et orchestrent leurs entités

## Conventions du projet
- Nommage **intentionnellement incorrect** à corriger : `roket` (→ rocket), `littel` (→ little), `mouve` (→ move), `Quite` (→ Quit)
- Animations : systèmes de frames avec cycles de 15 ticks (sauf boom : 10 ticks)
- Sprites : atlas horizontaux (N frames × largeur par texture)
- Spawn ennemis à x = screen_width() (1280), retirés à x < -200
- Collision : AABB via `rect_hit()` dans `utils.rs`

## Points d'attention
- `icon.rs` : 8000+ lignes de pixel data — ne jamais modifier manuellement
- Hitbox joueur (`175x60`) = taille du sprite, probablement trop grande pour un shmup
- Pas de système de pause actuellement
- Pas de sauvegarde du high score
- Chargement des textures : chaque ennemi charge sa texture à l'instanciation

## Assets (`assets/`)
- `textures/` : PNG pour bullets, ennemis, drops, backgrounds, player
- `music/` : `.ogg` par niveau (intro + loop), titre, victoire, game over
- `sounds/` : effets sonores (tir, impact, collecte, explosion, menus)

## Commandes utiles
```bash
cargo run           # lancer en dev
cargo build --release  # build optimisé
cargo check         # vérifier sans compiler
cargo clippy        # linter
```
