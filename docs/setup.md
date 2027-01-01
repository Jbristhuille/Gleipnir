# Installation et commandes courantes

Cette page explique comment préparer une machine Windows pour compiler le moteur et les jeux, puis les commandes utiles au quotidien. L'outil de visualisation a sa [propre installation](tools/viewer.md#installation).

## Installation

À faire une seule fois, dans un terminal PowerShell.

**1. Les outils C++ de Microsoft.** Rust s'en sert pour assembler le programme final. Ils pèsent plusieurs Go et demandent les droits administrateur.

```powershell
winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

L'installation peut aussi se faire à la main, depuis le [site de Visual Studio](https://visualstudio.microsoft.com/fr/downloads/) : choisir les « Build Tools », puis cocher « Développement Desktop en C++ ».

**2. Rust.** `rustup` installe le compilateur et Cargo, qui compile le projet, lance les tests et gère les bibliothèques.

```powershell
winget install --id Rustlang.Rustup -e
```

**3. Vérification.** Ouvrir un nouveau terminal, pour que les commandes soient reconnues, et lancer `cargo run -p snake` depuis la racine du dépôt. VS Code doit lui aussi être redémarré.

### Si Windows bloque les programmes

L'erreur « Une stratégie de contrôle d'application a bloqué ce fichier » (4551) vient du Contrôle intelligent des applications de Windows 11. Il n'autorise que les programmes signés ou déjà connus de Microsoft, ce que n'est jamais un jeu tout juste compilé. Il n'accepte pas les certificats créés soi-même et ne permet pas d'exception pour un dossier.

Il faut donc le désactiver pour développer, dans Sécurité Windows → Contrôle des applications et du navigateur → Paramètres de Contrôle intelligent des applications. La machine perd alors une protection, mais l'antivirus Microsoft Defender reste actif. Selon la version de Windows, la réactivation peut demander une réinstallation du système : lire le message affiché avant de confirmer.

## Version de Rust

La version utilisée est fixée dans `rust-toolchain.toml`, à la racine. rustup la télécharge de lui-même à la première commande. Pour en changer, il suffit de modifier ce fichier, puis de vérifier que tout compile et que les tests passent.

## Commandes courantes

Elles se lancent depuis la racine du dépôt.

| Commande | Effet |
|---|---|
| `cargo run -p snake` | Compile si nécessaire, puis lance le Snake |
| `cargo run -p snake --release` | Fait de même en version optimisée, plus longue à compiler |
| `$env:GLEIPNIR_FPS=1; cargo run -p snake` | Affiche dans le titre de la fenêtre le nombre d'images par seconde et le plus long délai entre deux images |
| `$env:GLEIPNIR_PROFILE='target/profile.csv'; cargo run -p snake --release` | Enregistre le temps de calcul de chaque image, et affiche un résumé en quittant |
| `cargo test` | Lance tous les tests |
| `cargo fmt` | Met en forme le code |
| `cargo clippy` | Signale les erreurs probables et les maladresses |

Par défaut, rien n'est affiché ni enregistré. Les variables `GLEIPNIR_FPS` et `GLEIPNIR_PROFILE` restent actives jusqu'à la fermeture du terminal, ou jusqu'à `$env:GLEIPNIR_FPS=0` et `$env:GLEIPNIR_PROFILE=''`. Elles s'écrivent ainsi dans PowerShell, et s'appliquent à tous les jeux.

Les programmes compilés se trouvent dans `target/debug/` ou, en version optimisée, dans `target/release/`. Ce dossier n'est pas versionné et peut être supprimé sans risque : Cargo le recrée.

## Partager un jeu

`node tools/package.js snake` produit `target/package/snake.zip`, à envoyer tel quel, par exemple sur Discord. Dans VS Code, le profil « Snake (package as zip) » de l'onglet « Exécuter et déboguer » fait de même. Il faut avoir installé [Node.js](tools/viewer.md#installation).

Le zip contient le jeu, un `LISEZMOI.txt` pour le joueur et les licences. Rien n'est à installer sur l'autre PC, qui doit être sous Windows 10 ou 11. Cette version n'ouvre pas de terminal : si le jeu ne peut pas démarrer, une fenêtre affiche l'erreur.

Le programme n'est pas signé. Au premier lancement, Windows peut afficher « Windows a protégé votre ordinateur » : il faut cliquer sur « Informations complémentaires », puis « Exécuter quand même ». Une signature payante ne l'éviterait pas pour quelques testeurs, car Windows se fie surtout à la réputation du programme. Sur certains PC sous Windows 11, le « Contrôle intelligent des applications » peut bloquer le jeu sans laisser ce choix.

Pour qu'un nouveau jeu puisse être partagé, il lui faut son propre `LISEZMOI.txt`, et une icône déclarée comme dans le Snake.

## Lancer et déboguer depuis VS Code

VS Code propose d'installer les deux extensions recommandées à l'ouverture du dépôt : `rust-analyzer`, qui aide à écrire le code, et C/C++ de Microsoft, qui sait aussi déboguer les programmes Rust compilés sous Windows. Elles sont facultatives, la ligne de commande suffit pour travailler.

Dans l'onglet « Exécuter et déboguer », choisir le profil « Snake », puis le lancer avec F5. Le jeu est recompilé si le code a changé, puis démarre. Un clic dans la marge, à gauche d'un numéro de ligne, pose un point d'arrêt : l'exécution s'y interrompt et les variables sont consultables, dans le jeu comme dans le moteur.

Le profil « Snake (measure performance) » lance la version optimisée et enregistre le temps de calcul de chaque image, comme décrit dans la page [Performance](performance.md). Le démarrer avec Ctrl+F5 plutôt que F5 : sans débogueur, il ne risque pas de fausser la mesure.

Si la compilation échoue, les erreurs apparaissent dans le panneau « Problèmes ». VS Code peut alors proposer de lancer quand même le jeu, dans sa version précédente : il vaut mieux refuser. Le réglage `debug.onTaskErrors`, à la valeur `showErrors`, évite la question.
