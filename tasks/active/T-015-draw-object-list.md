---
id: T-015
title: Afficher une liste d'objets
area: engine
created: 2026-12-31
blocked_by: [T-014]
---

## Contexte

À chaque image, le jeu [décrit ce qu'il faut afficher](../../docs/architecture.md#décrire-limage) : une liste d'objets, avec leur forme, leur position, leur taille et leur couleur. Le moteur ne conserve pas de scène.

## Objectif

Permettre au jeu de fournir la liste des objets à afficher et la caméra qui les cadre.

## Critères de validation

- Le Snake affiche une grille de 16 × 16 cubes et quelques cubes posés dessus, de tailles et de couleurs différentes.
- Cette liste et la caméra sont décrites par le jeu, sans aucune notion propre au Snake dans le moteur.
- Le plateau reste centré et entièrement visible dans une fenêtre large, haute ou petite, avec des marges si nécessaire.
- Le calcul du cadrage est couvert par des tests.

## Notes

La seule forme disponible est le cube, la sphère arrivant avec T-023. À cadrer : l'interface de dessin proposée au jeu, et la manière d'envoyer les objets à la carte graphique en peu d'ordres de dessin.
