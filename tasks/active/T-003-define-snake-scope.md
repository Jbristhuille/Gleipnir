---
id: T-003
title: Définir le périmètre du Snake
area: snake
created: 2026-12-24
---

## Contexte

La pile technique et l'architecture initiale sont posées. Le Snake est le premier jeu du projet : il doit donner au moteur sa fenêtre, sa boucle de jeu, ses entrées et son rendu élémentaire. Sans périmètre clair, il risque de grossir sans fin ou d'entraîner le moteur vers des fonctionnalités dont il n'a pas besoin.

## Objectif

Définir ce qu'est le Snake terminé, et trancher les choix de base qui conditionnent son développement :

- **Terrain** : plateau plat, volume 3D ou surface d'un cube, et dimensions de la grille.
- **Déplacement** : vitesse, évolution au fil de la partie, glissement d'une case à l'autre ou saut.
- **Règles** : effet des bords, collision avec soi-même, apparition de la nourriture, condition de victoire éventuelle.
- **Contrôles** : touches utilisées, directions absolues ou relatives au serpent, traitement des appuis rapprochés.
- **Caméra** : angle de la vue orthographique, fixe ou mobile.
- **Style visuel** : formes, couleurs, lumière et ombres éventuelles.
- **Interface** : affichage du score, pause, fin de partie et nouvelle partie, avec ou sans texte à l'écran.
- **Hors périmètre** : ce que cette version ne fera pas.

## Critères de validation

Chaque choix a été discuté et validé par l'humain. Le périmètre retenu est décrit dans `docs/games/snake.md`, référencé depuis le sommaire de la documentation, avec des critères permettant de dire sans ambiguïté que le jeu est terminé. Les besoins qui en découlent pour le moteur sont identifiés, et les premiers tickets de développement sont créés dans le backlog.

## Notes

À choix équivalent pour le joueur, on préfère l'option qui demande le moins au moteur. L'affichage de texte mérite une attention particulière : wgpu n'en fournit pas, ce serait donc un chantier à part entière.
