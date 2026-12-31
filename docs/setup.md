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
| `cargo test` | Lance tous les tests |
| `cargo fmt` | Met en forme le code |
| `cargo clippy` | Signale les erreurs probables et les maladresses |

Les programmes compilés se trouvent dans `target/debug/` ou, en version optimisée, dans `target/release/`. Ce dossier n'est pas versionné et peut être supprimé sans risque : Cargo le recrée.
