---
id: T-029
title: Ajouter l'accueil, la fin de partie et la relance
area: snake
created: 2026-12-31
blocked_by: [T-028]
---

## Contexte

La partie démarre dès l'ouverture, et il faut relancer le programme pour rejouer. Les différents moments du jeu sont décrits dans l'[interface](../../docs/games/snake.md#interface).

## Objectif

Enchaîner l'accueil, la partie, la fin et une nouvelle partie sans quitter le jeu.

## Critères de validation

- L'accueil affiche le titre, et Entrée lance la partie.
- La fin affiche « PERDU » ou « GAGNÉ » avec le score final, et Entrée relance une partie neuve.
- Le plateau et le rappel des contrôles restent visibles à chaque moment.
- Les passages d'un moment à l'autre sont couverts par des tests, y compris après une victoire.

## Notes

La pause fait l'objet de T-030.
