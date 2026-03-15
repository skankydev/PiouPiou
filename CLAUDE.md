# PiouPiou — CLAUDE.md

## Projet
Shmup (shoot'em up) 2D en Rust, 4 niveaux, fenêtre fixe 1280x720.
- **Langage** : Rust 2024 edition
- **Framework** : Macroquad 0.4.14 (rendu + audio)
- **Dépendances** : serde + serde_json (sauvegarde JSON)
- **Build** : `cargo run` pour lancer, `cargo build --release` pour distribuer

## Structure des sources (`src/`)
```
main.rs               — entry point, déclaration des modules, game loop
game.rs               — contrôleur principal, orchestration des états
game_state.rs         — enum GameState
config.rs             — configuration fenêtre (window_conf)
save.rs               — SaveData (volumes + high scores), chargement/sauvegarde save.json
name_entry.rs         — widget saisie 3 lettres style arcade (haut/bas lettre, gauche/droite curseur)
utils.rs              — rect_hit() collision AABB, draw_loading()
icon.rs               — données RGBA de l'icône embarquée (ne pas modifier)

main_title.rs         — écran titre + menu (New Game / Options / Credits / Quit)
game_over.rs          — écran game over (saisie nom si high score, top 5, menu)
victory.rs            — écran shop (entre les niveaux)
congratulations.rs    — écran fin de jeu (saisie nom si high score, top 5, menu)
credits.rs            — écran crédits
options.rs            — écran options (volume musique + SFX, sauvegarde dans save.json)

playing/
  playing.rs          — boucle de jeu principale (pause via Escape/P)
  player.rs           — entité joueur, contrôles, armes
  proto_player.rs     — données joueur sérialisables (transfert entre scènes)
  background.rs       — système de parallaxe
  layer.rs            — layer parallaxe individuelle
  enemy_manager.rs    — spawn des vagues, gestion des ennemis, barre de progression
  bullet_manager.rs   — gestion des bullets (joueur, ennemi, roquettes)
  boom.rs             — animation explosion
  enemy/
    master_enemy.rs   — trait MasterEnemy (get_hitbox par défaut : marge 10%)
    stupid.rs         — ennemi kamikaze simple
    basic.rs          — ennemi tireur
    drunk.rs          — ennemi sinusoïdal + ciblage
    tanker.rs         — ennemi lourd, tir radial 6 directions
  bullet/
    master_bullet.rs  — trait MasterBullet (get_hitbox par défaut : rect complet)
    proto_bullet.rs   — données bullet + enum BulletType
    player_bullet.rs  — bullet joueur
    enemy_bullet.rs   — bullet ennemi standard (rotation selon angle, 23x20, 3 frames)
    big_bullet.rs     — bullet lourde (Basic enemy)
    massive_bullet.rs — bullet massive (Tanker enemy, rotation selon angle, 28x8, 4 frames)
    rocket_bullet.rs  — roquette guidée (2 phases : lancement + guidage)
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
  move_speed_shop.rs     — vitesse de déplacement
  rocket_shop.rs         — niveau de roquettes
```

## Patterns architecturaux
- **State machine** : `GameState` enum (MainMenu, Playing, Victory, Congratulations, GameOver, Credit, Options, Quit), `Game` struct tient une instance optionnelle de chaque scène
- **Trait polymorphism** : `MasterEnemy`, `MasterBullet`, `MasterDrop`, `MasterShopElement` stockés en `Vec<Box<dyn Trait>>`
- **Proto pattern** : `ProtoPlayer` et `ProtoBullet` sont des structs de données pures pour le transfert entre scènes/systèmes
- **Manager pattern** : `EnemyManager` et `BulletManager` possèdent et orchestrent leurs entités
- **Save pattern** : `Game` tient un `SaveData` chargé au démarrage. Chaque écran qui en a besoin le reçoit par `.clone()` à sa création et le retourne modifié à `Game` qui le persiste (via `screen.save.clone()` + `self.save.save()`). Les écrans qui n'ont besoin que des volumes (Playing, Victory, MainTitle, Credits) font un `SaveData::load()` dans leur `new()`.

## Conventions du projet
- Animations : systèmes de frames avec cycles de 15 ticks (sauf boom : 10 ticks)
- Sprites : atlas horizontaux (N frames × largeur par texture)
- Spawn ennemis à x = screen_width() (1280), retirés à x < -200
- Collision : AABB rect-rect via `enemy.get_hitbox().overlaps(&bullet.get_hitbox())` dans `playing.rs`
- `take_hit()` sur l'ennemi : applique les dégâts sans vérification de position (la détection est faite en amont)
- Bullets directionnels : stockent `angle` en radians, utilisent `rotation` + `pivot` dans `DrawTextureParams`

## Chargement des textures
Les textures sont chargées **une seule fois** par les managers (`EnemyManager`, `BulletManager`) dans leur `new()`. Elles sont ensuite passées par `.clone()` à chaque entité — en macroquad, `.clone()` sur une `Texture2D` copie uniquement le pointeur GPU (pas les données), c'est donc peu coûteux.

## Système de sauvegarde (`save.json`)
- Fichier créé automatiquement au premier lancement avec des valeurs par défaut
- Contient : `music_volume` (f32), `sfx_volume` (f32), `high_scores` (Vec, top 5)
- High scores par défaut : 5 entrées "SKY" de 1000 à 5000
- `is_high_score(score)` : vrai si la liste a moins de 5 entrées ou si le score dépasse le plus bas
- `add_score(name, score)` : ajoute, trie par ordre décroissant, tronque à 5

## Points d'attention
- `icon.rs` : 8000+ lignes de pixel data — ne jamais modifier manuellement
- Hitbox joueur (`175x60`) = taille du sprite, probablement trop grande pour un shmup
- Hitbox ennemis : marge 10% de chaque côté (80% de la taille réelle) via `get_hitbox()` dans `master_enemy.rs`
- Pause : `Escape` ou `P` dans `Playing` — le timer de musique continue, le reste est figé
- Volumes sons : tous les `PlaySoundParams` utilisent `self.music_volume` ou `self.sfx_volume` (plus de valeurs hardcodées)
- Fade out musique en fin de niveau : part de `music_volume` et descend à 0 sur 3 secondes

## Assets (`assets/`)
- `textures/` : PNG pour bullets, ennemis, drops, backgrounds, player
- `music/` : `.ogg` par niveau (intro + loop), titre, victoire, game over, congratulations
- `sounds/` : effets sonores (tir, impact, collecte, explosion, menus)

## Commandes utiles
```bash
cargo run           # lancer en dev
cargo build --release  # build optimisé
cargo check         # vérifier sans compiler
cargo clippy        # linter
```
