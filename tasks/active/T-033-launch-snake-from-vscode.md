---
id: T-033
title: Lancer le Snake en mode débogage depuis VS Code
area: tools
created: 2026-12-31
blocked_by: [T-011]
---

## Contexte

Pendant le développement, le Snake se compile et se lance en ligne de commande, avec `cargo run -p snake`. L'[outil de visualisation](../../docs/tools/viewer.md#lancement) se lance déjà depuis l'onglet « Exécuter et déboguer » de VS Code, et le jeu doit être aussi simple à démarrer.

## Objectif

Compiler et lancer le Snake en mode débogage depuis VS Code, sans passer par la ligne de commande.

## Critères de validation

- Un profil « Snake » apparaît dans « Exécuter et déboguer », à côté de celui de l'outil de visualisation, qui fonctionne toujours.
- Le lancer recompile le jeu si le code a changé, puis le démarre.
- Si la compilation échoue, le jeu ne démarre pas et les erreurs sont visibles dans VS Code.
- Un point d'arrêt posé dans le code du jeu ou du moteur arrête l'exécution, et les variables sont consultables.
- Les extensions nécessaires et le lancement sont documentés. La ligne de commande reste utilisable sans VS Code.

## Notes

À réaliser de préférence juste après T-011, avant l'ouverture de la fenêtre (T-012).

VS Code ne sait pas déboguer Rust sans extension. À cadrer : l'extension de débogage, l'intérêt d'ajouter `rust-analyzer` pour l'aide à l'écriture du code, et la manière de recommander ces extensions. Actuellement, `.gitignore` exclut tout le dossier `.vscode/` sauf `launch.json`.
