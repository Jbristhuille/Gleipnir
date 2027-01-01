---
id: T-018
title: Lire le clavier
area: engine
created: 2026-12-31
blocked_by: [T-016]
---

## Contexte

Le moteur lit les entrées et le jeu leur donne un sens. Les touches sont repérées par leur position physique, pour que ZQSD devienne WASD sur un clavier QWERTY sans réglage. Les touches utiles sont listées dans les [contrôles du Snake](../../docs/games/snake.md#contrôles).

## Objectif

Transmettre au jeu les appuis de touches, exprimés dans les termes du moteur.

## Critères de validation

- Un cube se dirige avec les flèches et avec ZQSD.
- Échap quitte le jeu, à la demande du jeu et non du moteur.
- Un appui survenu entre deux mises à jour est transmis à la suivante, une seule fois, y compris si plusieurs mises à jour s'enchaînent. Des tests le vérifient.
- Plusieurs appuis survenus entre deux mises à jour sont transmis dans l'ordre.
- Aucun type de winit n'est visible depuis le jeu.

## Notes

La répétition automatique d'une touche maintenue ne doit pas compter comme un nouvel appui. Seules les touches utiles au Snake sont nécessaires : flèches, ZQSD, Entrée, Espace et Échap.
