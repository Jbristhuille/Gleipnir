---
id: T-039
title: Définir le périmètre du Snake 1.1
area: snake
created: 2027-01-02
blocked_by: []
---

## Contexte

Le Snake est terminé et figé par le tag `snake-v1.0`. Avant de passer à un autre jeu, l'humain souhaite le faire évoluer un peu. Plusieurs envies sont apparues, dont certaines étaient [hors périmètre](../../docs/games/snake.md#hors-périmètre) de la première version.

## Objectif

Décider ce que contient la version 1.1, et ce qu'elle laisse de côté.

## Critères de validation

- Chaque idée est retenue, reportée ou écartée, avec sa raison en une phrase.
- La [page du Snake](../../docs/games/snake.md) décrit la version 1.1 : comportement attendu, hors périmètre, besoins pour le moteur et conditions de fin.
- Les idées retenues sont découpées en tickets, avec leurs dépendances.
- L'humain a validé le périmètre et la liste des tickets.

## Notes

La version doit rester courte : quelques améliorations qui se voient ou s'entendent, pas une refonte.

Idées de départ, à compléter au cadrage :

- **Son** : bruitages (manger, perdre, gagner), musique ou non, et moyen de couper le son. Le moteur ne sait pas encore jouer de son : une bibliothèque serait à choisir.
- **Plein écran** : la touche pour y entrer et en sortir, et l'état au démarrage.
- **Souris** : des menus cliquables, sachant que le jeu se joue entièrement au clavier.
- **Assets** : des modèles ou des textures à la place des cubes. Leur licence serait à définir d'abord, comme le demandent les [conventions](../../docs/conventions.md#licence).

Selon les [principes](../../docs/principles.md#les-jeux-pilotent-le-moteur), le moteur ne reçoit une fonctionnalité que si le jeu en a réellement besoin : c'est le critère pour trancher.
