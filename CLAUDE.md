# Porte-clef sonore « Lemmy »

Cadeau de Noël pour Marie-line, fan de Motörhead. C'est un porte-clef avec un bouton : chaque appui joue une phrase courte (ex. « You're so cool Marie-line! ») prononcée avec une voix de type Lemmy, générée en amont par une IA de synthèse vocale.

**Date limite : 16 janvier 2027** (date de la fête de Noël).

## Mode de travail

- L'utilisateur veut écrire le code lui-même. Par défaut : expliquer, orienter, relire, signaler les erreurs. Ne pas livrer la solution complète, sauf demande explicite.
- Réponses concises et factuelles, sans éloges. Sur un point incertain (API, brochage), le dire et vérifier plutôt que deviner.
- L'API d'esp-hal évolue entre les versions, et le module I2S est `unstable`. Ne jamais se fier à la mémoire pour une signature. Vérifier dans la doc de la version exacte présente dans `Cargo.lock` (docs.rs) ou dans les exemples du dépôt `esp-rs/esp-hal` au tag correspondant.

## Matériel

| Composant | Référence |
|---|---|
| MCU | Seeed Studio XIAO ESP32C3 (RISC-V, 400 Ko SRAM, 4 Mo flash, chargeur LiPo intégré, USB-Serial-JTAG natif) |
| Batterie | EEMB LiPo 3,7 V 300 mAh 602030 (LP602030), fils rouge (+) / noir (−) avec connecteur JST 2.0 |
| Ampli | MAX98357A, I2S, classe D, mono 3 W, breakout HW-792 (reçu en 2 exemplaires) |
| Haut-parleur | 2 W, 8 Ω |
| Bouton | bouton-poussoir, actif à l'état bas |

L'ESP32-C3 n'a pas de DAC : toute la sortie audio passe par l'I2S vers le MAX98357A.

### Brochage proposé (à valider au montage)

| Fonction | Pin XIAO | GPIO | Remarque |
|---|---|---|---|
| Bouton | D1 | GPIO3 | Pull-up interne, appui = LOW. Doit être dans GPIO0–5 pour réveiller depuis le deep sleep. |
| I2S BCLK | D4 | GPIO6 | |
| I2S WS / LRC | D5 | GPIO7 | |
| I2S DIN | D10 | GPIO10 | |
| Ampli SD (shutdown) | D2 | GPIO4 | LOW = ampli coupé (avant le sommeil) |
| Ampli VIN | — | — | Sur BAT+ (2,5–5,5 V), pas sur 3V3 : les pics de courant de l'ampli ne doivent pas tirer sur le régulateur du MCU |
| Ampli GND | GND | — | |
| HP + / − | — | — | Sur les bornes de sortie du MAX98357A, aucun code |

Les pastilles du XIAO sont marquées D0–D10, pas en numéros GPIO : DIN → D10, BCLK → D4, LRC → D5, SD → D2. Vérifier sur le brochage officiel Seeed avant de souder. Conseil : premier test sur plaque d'essai, alimenté en USB (VIN ampli provisoirement sur 5V).

Pins à éviter :
- GPIO2, GPIO8 et GPIO9 sont des broches de strapping. GPIO9 est en plus le bouton BOOT.
- GPIO20/21 correspondent à UART0. La ROM y émet au boot.

### Constats à la réception du matériel (18/12/2026)

- **Batterie** : pas de broches BAT sur le XIAO. Ce sont deux pastilles CMS au dos, marquées « BAT », entre D2 et D3 (− en haut, + en bas sur la sérigraphie). Décision de l'utilisateur : couper le connecteur JST et souder les fils directement sur les pastilles (appareil non destiné à être modifié). Vérifier rouge = + au multimètre, couper et souder un fil à la fois. Prévoir aussi un fil de BAT+ vers VIN de l'ampli pour la version finale.
- Le câble fourni avec le XIAO est l'**antenne Wi-Fi/BLE** (connecteur U.FL entre BOOT et RESET), inutile pour ce projet.
- **Bouton** à 4 pattes : une patte sur D1, la patte **en diagonale** sur **GND** (pas 3V3 : pull-up interne, actif à l'état bas).
- **Sortie haut-parleur** de l'ampli : les deux petits trous marqués − / + (côté composants), où se soude le bornier vert fourni. « 3W » et « 4-8Ω » ne sont que de la sérigraphie. Aucune des deux sorties ne doit être reliée à GND (sortie en pont).
- **Barrettes de broches** : à souder sur l'ampli et le XIAO pour la breadboard (un simple emboîtement donne des contacts intermittents). Sur le XIAO : support plastique et longues broches **côté inscriptions**, soudure côté composants, pour garder USB et BOOT accessibles. Ampli : puce vers le haut. Pour la version finale, couper les broches à ras et souder les fils dessus.
- L'utilisateur n'avait jamais soudé : commencer par l'ampli (un exemplaire de rechange), puis le XIAO (un seul exemplaire).

### Câblage sur breadboard (tests, alimentation USB)

| XIAO | Vers | État |
|---|---|---|
| D1 | bouton | fait |
| GND | bouton (patte opposée en diagonale) | fait |
| D2 | SD ampli | fait |
| D4 | BCLK ampli | fait |
| D5 | LRC ampli | fait |
| D10 | DIN ampli | fait |
| VUSB | Vin ampli | fait (provisoire, BAT+ en version finale) |
| GND | GND ampli | fait (via le rail −) |

GAIN non connecté. Haut-parleur sur le bornier de sortie.

Broche SD du MAX98357A : sur le breakout, laissée flottante, elle sélectionne le mix (L+R)/2. Pilotée à 3,3 V par un GPIO, elle peut ne sélectionner que le canal gauche. Envoyer donc le même échantillon sur les deux canaux. GAIN non connecté = 9 dB.

## Toolchain et projet

- Projet généré avec `esp-generate` (la puce se passe en option `-o esp32c3`, plus avec `--chip`). Options retenues :
  - `unstable-hal` (obligatoire pour l'I2S) ;
  - logging via `esp-println` + `log` ;
  - **pas d'Embassy** : le programme est séquentiel, l'API bloquante suffit ;
  - flash avec **espflash**, pas probe-rs.
- Toolchain **stable** officielle, pas la toolchain `esp`, qui n'est utile que pour les puces Xtensa. `rust-toolchain.toml` :
  ```toml
  [toolchain]
  channel = "stable"
  components = ["rust-src"]
  targets = ["riscv32imc-unknown-none-elf"]
  ```
- `#![no_std]`, `#![no_main]`, bare-metal avec esp-hal 1.x.
- Fixer la version d'esp-hal dans `Cargo.toml`.
- Commandes :
  - `cargo build --release`
  - `cargo run --release` : flash et moniteur série.

## Audio

- **Pas de carte SD, pas de décodage MP3 sur la puce.** Les phrases sont embarquées dans le binaire.
- `sources/` : fichiers d'origine générés par l'IA (`.wav`, `.mp3`), jamais modifiés. `assets/` : fichiers `.raw` produits, embarqués dans le binaire.
- Conversion côté PC : `./script.sh` traite tous les fichiers de `sources/` (les `.wav` puis les `.mp3`, par ordre alphabétique) vers `assets/phraseN.raw`. Pour chaque fichier, il lance ffmpeg (`-y`, `-ac 1 -ar 16000 -f s16le`) avec la chaîne `-af` suivante :
  - `highpass=f=250` : coupe les graves que le haut-parleur ne reproduit pas. Valeur provisoire, à caler sur le Fs du haut-parleur, encore inconnu.
  - `equalizer=f=3000:g=3` : accentue la zone d'intelligibilité.
  - `acompressor=ratio=4:attack=5:release=100:makeup=3` : réduit les pics et remonte le volume perçu.
  - `alimiter=limit=0.89:level=0` : plafonne vers −1 dBFS. `level=0` empêche `alimiter` de renormaliser à 0 dB. Les `.raw` doivent être régénérés après cette correction (avant, pics mesurés à −0,0 dB sur phrase1, 2 et 5).
  - Format de sortie : PCM brut, mono, 16 kHz, signé 16 bits little-endian.
  - Vérifier les niveaux : `ffmpeg -f s16le -ar 16000 -ch_layout mono -i assets/phraseN.raw -af volumedetect -f null -`. Écouter : `ffplay -f s16le -ar 16000 -ch_layout mono assets/phraseN.raw`.
  - Les réglages fins se feront à l'oreille sur le vrai haut-parleur.
- Inclusion : tableau écrit à la main `static SOUNDS: [&[u8]; N]` dans `src/bin/main.rs`, avec `include_bytes!("../../assets/phraseN.raw")`. Le chemin est relatif au fichier source. Pas de génération par `build.rs` : celui d'esp-generate est conservé tel quel. S'il faut un jour y ajouter du code, le placer après `linker_be_nice()`. Ajouter une phrase revient à mettre à jour le tableau et sa taille.
- Actuellement 4 phrases (19/12 : un doublon supprimé de `sources/`, `assets/` et du tableau). Objectif : en ajouter 2 ou 3.
- Les `.raw` (s16le) sont poussés **tels quels** : `push(&[u8])` copie les octets de la flash vers le tampon DMA en RAM, l'ordre little-endian est celui attendu par l'I2S, et l'alignement n'importe pas. Pas de conversion `i16::from_le_bytes`. Le DMA ne lit que la RAM, jamais la flash.
- Budget mémoire : 32 Ko/s, donc environ 1 Mo pour 10 phrases de 3 s. La flash fait 4 Mo, moins le binaire.
- Sortie : I2S Philips standard (`TdmConfig::new_tdm_philips()`), `DataFormat::Data16Channel16`, 16 kHz, en DMA, avec `Channels::MONO`. D'après la doc d'esp-hal 1.2.3, MONO = deux canaux avec les mêmes données : le matériel duplique, pas de duplication manuelle. **Confirmé à l'oreille le 19/12** : bonne hauteur, pas besoin de `STEREO`.
- Pas de MCLK (le MAX98357A n'en a pas) : ne pas appeler `with_mclk`.

### Tampon DMA (`DmaTxStreamBuf`, esp-hal 1.2.3)

- Créé par `dma_tx_stream_buffer!(4 * 4096, 1024)` : 16 Ko en RAM, initialisé à zéro, 16 descripteurs de 1024 octets. (Avec `4 * 4092`, copié de la doc, les morceaux faisaient 1023 octets : 4092 = `CHUNK_SIZE` par défaut, plus grand multiple de 4 ≤ 4095, limite du champ taille 12 bits d'un descripteur.) `DmaTxStreamBuf::new` exige au moins 4 descripteurs. Le DMA le consomme à 32 Ko/s (mono 16 bits 16 kHz).
- `push` ne copie que ce qui tient dans la place libre et renvoie le nombre d'octets copiés : boucle `while written < sentence.len()` avec `push(&sentence[written..])`.
- Un morceau n'est confié au DMA qu'une fois plein : le dernier morceau incomplet (≤ 1023 octets, ~32 ms) n'est probablement pas joué. À vérifier à l'oreille ; sinon compléter avec des zéros.
- Au `write`, sans pré-remplissage, **tout** le contenu du tampon est envoyé en premier : ~0,25 s de silence s'il contient des zéros. Accepté.
- `write` consomme `I2sTx` et le tampon ; `wait()` les rend : ils sont réassignés dans les variables `mut` déclarées avant la boucle. Avec `DEEP_SLEEP = true`, la boucle ne fait qu'un tour (`sleep_deep` renvoie `!`), mais les réassignations restent nécessaires pour le mode sans sommeil.
- Piège de réutilisation : le compteur interne `pre_filled` n'est jamais remis à zéro, et les octets de la lecture précédente restent dans le tampon (ils seraient rejoués). Solution retenue avant chaque lecture : `split()` → `fill(0)` sur les octets → `DmaTxStreamBuf::new(descr, buffer)`.
- Choix de la phrase : **lecture dans l'ordre**, en boucle (décision de l'utilisateur : pas d'aléatoire ; le seul besoin est de ne pas rejouer deux fois de suite la même phrase). L'index est dans `static ACTUAL: portable_atomic::AtomicUsize` avec `#[ram(unstable(rtc_fast, persistent))]`, pour survivre au deep sleep.
  - Les atomiques acceptés par `persistent` sont ceux de `portable_atomic`, pas de `core::sync::atomic` (dépendance `portable-atomic = "1.15"` ajoutée). Pas de `static mut` : `load`/`store` avec `Ordering::Relaxed`, sans `unsafe`.
  - Le C3 n'a que de la RAM RTC fast (8 Ko), pas de `rtc_slow`.
  - Une valeur persistante peut être corrompue après certains resets : l'index est vérifié (`>= SOUNDS.len()` → 0) avant tout accès au tableau.

## Cycle de fonctionnement (version finale)

1. Réveil depuis le deep sleep par l'appui bouton (GPIO3, niveau bas). Le réveil équivaut à un reboot.
2. Mise à l'état haut de la broche SD de l'ampli.
3. Choix et lecture d'une phrase en I2S, jusqu'à la fin.
4. Mise à l'état bas de la broche SD (ampli coupé).
5. Attente du relâchement du bouton, pour éviter un réveil immédiat.
6. Configuration du réveil sur GPIO3 bas, puis entrée en deep sleep.

Objectif de consommation au repos : quelques dizaines de µA. Le XIAO n'a pas d'interrupteur, la batterie est branchée en permanence.

## Développement

**Avancement au 19/12/2026** : matériel reçu, câblage sur breadboard terminé. Barrettes de l'ampli soudées et vérifiées au multimètre le 19/12 (DT830B, sans buzzer : Ω 200 / ▶| / V⎓ 20) : aucun pont entre broches voisines ni Vin–GND (« 1 »), test diode rouge sur GND → ~600 sur toutes les broches de signal. XIAO soudé et vérifié (5V = 4,9 V, 3V3 = 3,3 V sous USB). GND ampli ajoutée, haut-parleur branché. Flash depuis WSL2 via usbipd-win (`usbipd attach --wsl --auto-attach --busid <BUSID>`, XIAO = `303a:1001`). **19/12 : premier test réussi avec `DEEP_SLEEP = false`** (après réajustement du bouton sur la breadboard) : un appui joue une phrase. `Channels::MONO` confirmé à l'oreille (bonne hauteur), phrases dans l'ordre. Restent à vérifier : fin de phrase non coupée, pas de restes. **Prochaine séance (20/12)** : trouver 2-3 phrases supplémentaires, puis commencer l'assemblage final. esp-hal 1.2.3 (`~1.2.3` dans `Cargo.toml` ; ne pas passer en 1.3 : `esp-bootloader-esp-idf 0.6` exige `~1.2`). `level=0` corrigé dans `script.sh`.

Code actuel de `main.rs` (compile sans warning), étapes 3 à 5 écrites d'un bloc :
- Bouton GPIO3 en `Input` (pull-up interne), `listen(Event::LowLevel)` + `apply_wakeup_config(&WakeupConfig::default().with_low_power_path(true))`, appelés une fois avant la boucle. Sans source de réveil, `sleep_deep` panique et la puce ne se réveille plus.
- Condition de lecture : `button.is_low() || button.caused_wakeup()` (l'appui bref, déjà relâché au démarrage, joue quand même). Anti-rebond 50 ms, `continue` si bouton haut et pas de réveil par le bouton. `caused_wakeup()` est enregistré au démarrage par esp-hal (`record_wakeup`) et n'est pas effacé par `listen`/`apply_wakeup_config`.
- SD haut → tampon reconstruit → lecture de `SOUNDS[ACTUAL]` → `ACTUAL` avancé → `wait` → SD bas → log → attente du relâchement (polling 100 ms) → 30 ms d'anti-rebond (un pad au niveau de réveil à l'entrée en sommeil réveille aussitôt) → `LowPower::new(peripherals.LPWR).sleep_deep(rtc_config)`.
- Un réveil causé par un rebond joue aussi une phrase (compromis accepté pour gérer l'appui bref).
- `rtc_config = RtcSleepConfig::default()` pour l'instant. `RtcSleepConfig::deep()` (réglages basse consommation) est à essayer sur la carte, mais il active `rtc_fastmem_pd_en` : vérifier qu'`ACTUAL` survit quand même (logger l'index au démarrage). Décision de l'utilisateur : attendre le matériel pour trancher.

Prochaines étapes (une fois les soudures et le câblage terminés) :
1. Premiers tests audio avec `DEEP_SLEEP = false` (en haut de `main.rs`) : en deep sleep, l'USB disparaît juste après chaque lecture. **Repasser à `true` pour la version finale.** Le `sleep_deep` est dans un `if DEEP_SLEEP`, et les réassignations après `wait()` sont remises en permanence, pour que la boucle puisse refaire un tour. Conseillé : `const` plutôt que `static` (actuellement `static`). Vérifier qu'aucun warning n'apparaît avec `true`.
2. Son : vitesse/hauteur en `MONO`, pas de restes de la phrase précédente, fin de phrase non coupée, log `Ok(())`.
3. Réveil : appui bref et long jouent une phrase, pas de réveil intempestif. Si réveils intempestifs : pull-up externe 10 kΩ entre D1 et 3V3 (la doc de `WakeupConfig` le recommande pour un réveil sur niveau bas).
4. Persistance d'`ACTUAL` avec `default()` puis `deep()`. Vérifier aussi si un flash espflash remet `ACTUAL` à zéro (inconnu).
5. Consommation au repos, et état de la broche SD de l'ampli pendant le sommeil : les pads peuvent être isolés, GPIO4 n'est alors plus tenu bas. Si le breakout a un pull-up sur SD, l'ampli resterait allumé.

Notions déjà expliquées à l'utilisateur (ne pas répéter) : I2C vs I2S, `Input` + pull-up vs `Output`, deep sleep = reboot au réveil (`sleep_deep` renvoie `!`, `main` repart du début), rôle du DMA et du tampon RAM, bouton actif bas câblé vers GND, technique de soudure des barrettes (chauffer pastille + broche, étain sur la jonction, cône brillant, ponts), descripteurs DMA (liste chaînée, champ `owner`, tampon circulaire), tampon = buffer, fonctionnement de `push`, `I2s` vs `i2s_tx` (TX = l'ESP émet, RX inutile), `Result` / `unwrap`, ownership de `write`/`wait`, `static mut` et `unsafe`, atomiques, RTC fast vs slow, anti-rebond à l'appui et au relâchement.

- **Étape 1** : template généré, logs visibles sur le moniteur série. Les logs restent à vérifier sur la carte.
- **Étape 2** : lecture d'un son de test (sinus généré en code) en I2S. Sautée.
- **Étape 3** : lecture d'une phrase embarquée. Code écrit, à tester sur la carte.
- **Étape 4** : bouton avec anti-rebond, phrases dans l'ordre. Code écrit, à tester sur la carte.
- **Étape 5** : deep sleep et réveil GPIO. Code écrit avant les tests des étapes 3 et 4, à tester sur la carte.

En deep sleep, le port USB disparaît et le flash échoue. Pour remettre la carte en mode téléchargement : maintenir **BOOT**, appuyer sur **RESET**, relâcher BOOT, puis `cargo run`.

## Hors périmètre / à décider plus tard

- Mesure de la tension batterie : il faudrait un pont diviseur sur une entrée ADC, non câblé par défaut sur le XIAO.
- Boîtier et intégration mécanique du porte-clef.