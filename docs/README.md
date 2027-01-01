# Documentation de Gleipnir

Point d'entrée de la documentation du projet. Elle est la source de vérité sur les objectifs, les règles et les procédures.

## Sommaire

- [Vision](vision.md) — ce qu'est le projet, et ce qu'il n'est pas
- [Principes](principles.md) — règles durables qui guident les décisions
- [Architecture](architecture.md) — organisation du dépôt, frontière moteur/jeu, boucle de jeu
- [Installation](setup.md) — préparer sa machine, compiler, lancer, tester
- [Performance](performance.md) — mesurer le temps de calcul, résultats de référence
- [Conventions](conventions.md) — langue, commits, secrets, licence
- [Workflow](workflow.md) — boucle de travail, tickets, rétrospectives

## Jeux

Chaque jeu a sa page, qui décrit son périmètre et ce qui permet de le considérer comme terminé.

- [Snake](games/snake.md) — premier jeu, un Snake sur plateau plat affiché en 3D

## Rétrospectives

À la fin de chaque jeu, une page fait le point sur ce qui a été appris et ce qu'il faut améliorer.

- [Snake](retrospectives/snake.md) — premier jeu, janvier 2027

## Outils

- [Outil de visualisation](tools/viewer.md) — parcourir la documentation et les tickets dans un navigateur

## Décisions

Les choix techniques structurants sont consignés dans `decisions/`, à raison d'un fichier court par décision : le contexte, le choix et ses raisons, les options écartées, les conséquences et ce qui amènerait à le revoir. Une décision abandonnée n'est pas effacée : une nouvelle la remplace, et l'ancienne y renvoie.

- [001 — Langage du moteur : Rust](decisions/001-rust-as-engine-language.md)
- [002 — API graphique : wgpu](decisions/002-wgpu-as-graphics-api.md)
- [003 — Fenêtrage et entrées : winit](decisions/003-winit-for-windowing.md)
- [004 — Calculs 3D : glam](decisions/004-glam-for-math.md)
- [005 — Outillage : Node.js](decisions/005-node-for-tooling.md)
- [006 — Affichage du texte : fontdue et Rubik](decisions/006-fontdue-for-text.md)
