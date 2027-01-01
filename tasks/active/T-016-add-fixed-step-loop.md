---
id: T-016
title: Mettre en place la boucle à pas fixe
area: engine
created: 2026-12-31
blocked_by: [T-015]
---

## Contexte

La simulation avance à pas fixe, 60 fois par seconde de temps simulé, quelle que soit la fréquence d'affichage. Le principe et ses raisons sont décrits dans la [boucle de jeu](../../docs/architecture.md#boucle-de-jeu).

## Objectif

Faire appeler le jeu par le moteur : préparation, mises à jour à pas fixe, puis dessin.

## Critères de validation

- Le jeu fournit la préparation, la mise à jour et le dessin, et le moteur les appelle.
- Un cube se déplace à la même vitesse quelle que soit la fréquence d'affichage.
- Des tests, sans fenêtre ni attente réelle, vérifient le nombre de mises à jour pour différents temps écoulés, y compris aucune, et la limite de rattrapage après un long blocage.
- Le dessin ne peut pas modifier l'état du jeu.

## Notes

Le mouvement peut encore paraître saccadé : l'interpolation fait l'objet de T-017. À cadrer : la forme de l'interface entre le moteur et le jeu, et la valeur de la limite de rattrapage.
