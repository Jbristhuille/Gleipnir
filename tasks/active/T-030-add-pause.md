---
id: T-030
title: Ajouter la pause
area: snake
created: 2026-12-31
blocked_by: [T-029]
---

## Contexte

Le joueur doit pouvoir interrompre sa partie, et ne pas la perdre parce qu'il a changé de fenêtre. Le moteur ne signale pas encore la perte du focus au jeu.

## Objectif

Mettre la partie en pause, à la demande du joueur ou lorsque la fenêtre perd le focus.

## Critères de validation

- Espace met en pause et reprend la partie exactement où elle en était.
- La pause affiche « PAUSE » et le score.
- La perte du focus pendant une partie la met en pause, et son retour ne la reprend pas.
- La pause est sans effet à l'accueil et en fin de partie.
- Ces comportements sont couverts par des tests.

## Notes

Le moteur se contente de signaler la perte du focus : c'est le jeu qui décide d'en faire une pause. À préciser au cadrage : le sort des directions pressées pendant la pause.
