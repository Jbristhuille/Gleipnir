# Documentation de Gleipnir

Point d'entrée de la documentation du projet. Elle est la source de vérité sur les objectifs, les règles et les procédures.

## Sommaire

- [Vision](vision.md) — ce qu'est le projet, et ce qu'il n'est pas
- [Principes](principles.md) — règles durables qui guident les décisions
- [Architecture](architecture.md) — organisation du dépôt, frontière moteur/jeu, boucle de jeu
- [Conventions](conventions.md) — langue, commits, secrets, licence
- [Workflow](workflow.md) — cycle d'une tâche, tickets, rétrospectives

## Jeux

Chaque jeu a sa page, qui décrit son périmètre et ce qui permet de le considérer comme terminé.

- [Snake](games/snake.md) — premier jeu, un Snake sur plateau plat affiché en 3D

## Outils

- [Outil de visualisation](tools/viewer.md) — parcourir la documentation et les tickets dans un navigateur

## Décisions

Les choix techniques structurants sont consignés dans `decisions/`, à raison d'un fichier court par décision : le contexte, le choix et ses raisons, les options écartées, les conséquences et ce qui amènerait à le revoir. Une décision abandonnée n'est pas effacée : une nouvelle la remplace, et l'ancienne y renvoie.

- [001 — Rust comme langage du moteur](decisions/001-rust-as-engine-language.md)
- [002 — wgpu comme API graphique](decisions/002-wgpu-as-graphics-api.md)
- [003 — winit pour le fenêtrage et les entrées](decisions/003-winit-for-windowing.md)
- [004 — glam pour les calculs 3D](decisions/004-glam-for-math.md)
- [005 — Node.js pour l'outillage](decisions/005-node-for-tooling.md)
