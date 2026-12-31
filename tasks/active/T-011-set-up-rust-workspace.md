---
id: T-011
title: Installer Rust et créer le workspace
area: engine
created: 2026-12-31
blocked_by: []
---

## Contexte

Le dépôt ne contient pas encore de code Rust, et ni Rust ni les outils de compilation C++ de Visual Studio, dont il a normalement besoin sous Windows, n'ont été trouvés sur la machine de développement. L'organisation à mettre en place est décrite dans l'[architecture](../../docs/architecture.md#organisation-du-dépôt).

## Objectif

Disposer d'un workspace Cargo qui compile, avec la bibliothèque `engine` et le programme `games/snake`, qui l'utilise.

## Critères de validation

- `cargo run -p snake` compile et exécute un programme qui appelle une fonction du moteur.
- `cargo test` exécute au moins un test et réussit.
- `Cargo.lock` est versionné et le dossier `target/` est ignoré par Git.
- L'installation et les commandes courantes sont documentées, de façon à pouvoir être refaites à la main.

## Notes

L'installation des outils demande l'accord de l'humain, et peut-être des droits d'administrateur. À cadrer : l'édition de Rust, la manière de fixer sa version, et l'emplacement de la documentation d'installation. Aucune bibliothèque externe n'est ajoutée ici.
