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
| Batterie | EEMB LiPo 3,7 V 300 mAh 602030, connecteur JST 2.0 (à souder sur les pastilles BAT+/BAT- au dos du XIAO, vérifier la polarité) |
| Ampli | MAX98357A, I2S, classe D, mono 3 W |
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

Pins à éviter :
- GPIO2, GPIO8 et GPIO9 sont des broches de strapping. GPIO9 est en plus le bouton BOOT.
- GPIO20/21 correspondent à UART0. La ROM y émet au boot.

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
  - `alimiter=limit=0.89` : plafonne vers −1 dBFS. **À corriger** : ajouter `:level=0`, sinon `alimiter` renormalise à 0 dB. Mesuré : pics à −0,0 dB sur phrase1, 2 et 5.
  - Format de sortie : PCM brut, mono, 16 kHz, signé 16 bits little-endian.
  - Vérifier les niveaux : `ffmpeg -f s16le -ar 16000 -ch_layout mono -i assets/phraseN.raw -af volumedetect -f null -`. Écouter : `ffplay -f s16le -ar 16000 -ch_layout mono assets/phraseN.raw`.
  - Les réglages fins se feront à l'oreille sur le vrai haut-parleur.
- Inclusion : tableau écrit à la main `static PHRASES: [&[u8]; 5]` dans `src/bin/main.rs`, avec `include_bytes!("../../assets/phraseN.raw")`. Le chemin est relatif au fichier source. Pas de génération par `build.rs` : celui d'esp-generate est conservé tel quel. S'il faut un jour y ajouter du code, le placer après `linker_be_nice()`. Ajouter une phrase revient à mettre à jour le tableau et sa taille.
- Actuellement 5 phrases, environ 2,3 à 3,3 s chacune, 468 Ko au total.
- `include_bytes!` fournit des `u8` sans alignement garanti. Lire les échantillons avec `i16::from_le_bytes` et les copier dans un tampon DMA en RAM, en stéréo dupliquée. À vérifier : à ma connaissance, le GDMA de l'ESP32-C3 ne lit pas directement la flash.
- Budget mémoire : 32 Ko/s, donc environ 1 Mo pour 10 phrases de 3 s. La flash fait 4 Mo, moins le binaire.
- Sortie : I2S Philips standard, 16 bits, 16 kHz, en DMA. Données dupliquées en stéréo (cf. broche SD ci-dessus).
- Choix de la phrase : aléatoire avec le RNG matériel d'esp-hal. Option : éviter de rejouer deux fois de suite la même phrase, en mémorisant la dernière en mémoire RTC, qui survit au deep sleep.

## Cycle de fonctionnement (version finale)

1. Réveil depuis le deep sleep par l'appui bouton (GPIO3, niveau bas). Le réveil équivaut à un reboot.
2. Mise à l'état haut de la broche SD de l'ampli.
3. Choix et lecture d'une phrase en I2S, jusqu'à la fin.
4. Mise à l'état bas de la broche SD (ampli coupé).
5. Attente du relâchement du bouton, pour éviter un réveil immédiat.
6. Configuration du réveil sur GPIO3 bas, puis entrée en deep sleep.

Objectif de consommation au repos : quelques dizaines de µA. Le XIAO n'a pas d'interrupteur, la batterie est branchée en permanence.

## Développement

**Avancement au 16/12/2026** : matériel pas encore reçu. Le template est généré (esp-hal 1.2.3 dans `Cargo.lock`). Les 5 phrases sont converties et embarquées, et `cargo build --release` passe, avec un avertissement normal : `PHRASES` n'est pas encore utilisé. Prochaine étape : écrire le code I2S + DMA du sinus (étape 2), compilable sans carte. Avant cela, corriger `level=0` dans `script.sh`.

- **Étape 1** : template généré, logs visibles sur le moniteur série. Les logs restent à vérifier sur la carte.
- **Étape 2** : lecture d'un son de test (sinus généré en code) en I2S.
- **Étape 3** : lecture d'une phrase embarquée.
- **Étape 4** : bouton en polling dans une boucle, avec anti-rebond, et phrase aléatoire. **Sans deep sleep.**
- **Étape 5** : ajout du deep sleep et du réveil GPIO, à la fin seulement.

En deep sleep, le port USB disparaît et le flash échoue. Pour remettre la carte en mode téléchargement : maintenir **BOOT**, appuyer sur **RESET**, relâcher BOOT, puis `cargo run`.

## Hors périmètre / à décider plus tard

- Mesure de la tension batterie : il faudrait un pont diviseur sur une entrée ADC, non câblé par défaut sur le XIAO.
- Boîtier et intégration mécanique du porte-clef.