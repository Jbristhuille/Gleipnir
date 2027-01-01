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

## Suivi

### 2027-01-01 19:28 — Claude

Choix validés au cadrage :

- **Rythme** : le serpent progresse vers la case suivante à chaque mise à jour. Une fois arrivé, il prend le virage suivant et les règles avancent d'un pas.
- **Glissement** : chaque morceau glisse vers la case de celui qui le précède. Un nouveau morceau apparaît sous la queue, qui le découvre en s'éloignant.
- **Nourriture** : les règles la considèrent mangée dès que la tête commence à entrer dans sa case. L'ancienne reste donc affichée jusqu'à l'arrivée de la tête, et la nouvelle apparaît à ce moment.
- **Départ** : dès l'ouverture, comme prévu. Sans appui, le mur est atteint en un peu plus d'une seconde, jusqu'à l'accueil de T-029.
- **Code** : `glide.rs` pour la progression et les positions, `drawing.rs` pour l'affichage, `main.rs` pour le clavier et l'enchaînement.

### 2027-01-01 19:38 — Claude

Premiers essais : le jeu fonctionne bien, mais les contrôles donnent une impression de lourdeur, les virages semblant pris un peu tard. Le sujet est traité dans T-035.
