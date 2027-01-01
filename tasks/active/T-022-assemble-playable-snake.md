---
id: T-022
title: Assembler un Snake jouable
area: snake
created: 2026-12-31
blocked_by: [T-017, T-018, T-020, T-021]
---

## Contexte

Le moteur sait afficher, animer et lire le clavier ; les règles sont écrites et testées séparément. Les réunir donne la première version jouable du [Snake](../../docs/games/snake.md), avec des cubes pour toute apparence.

## Objectif

Pouvoir jouer une partie de Snake, du départ à la défaite.

## Critères de validation

- Le serpent se dirige au clavier, mange, grandit et accélère.
- Il glisse d'une case à la suivante sans saccade, y compris dans les virages et lorsqu'il grandit.
- Les virages serrés tapés rapidement sont respectés.
- La défaite arrête le mouvement.
- La tête, le corps, la nourriture et le plateau se distinguent par leur couleur.

## Notes

La partie démarre dès l'ouverture, et il faut relancer le programme pour rejouer jusqu'à T-029. L'apparence définitive relève de T-025. C'est le bon moment pour noter les premières impressions de jeu.
