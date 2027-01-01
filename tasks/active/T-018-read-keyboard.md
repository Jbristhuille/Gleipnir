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

## Suivi

### 2027-01-01 19:08 — Claude

Choix validés au cadrage :

- **Interface** : `update` reçoit un `Context`, qui donne les appuis dans l'ordre avec `pressed_keys()` et permet de demander la fermeture avec `quit()`.
- **Noms des touches** : le type `KeyCode` suit la norme W3C [UI Events code](https://www.w3.org/TR/uievents-code/), qui repère les touches par leur position. `KeyW` désigne donc la touche Z d'un clavier AZERTY.
- **Appuis ignorés** : la répétition d'une touche maintenue, et une touche déjà enfoncée quand la fenêtre retrouve le focus.
- **Touche maintenue** : le moteur ne permet pas encore de savoir si une touche est enfoncée. Un jeu qui déplace un personnage en aura besoin, et cela s'ajoutera à `Context`.
- **Essai** : dans le Snake, un cube avance dans la dernière direction demandée et s'arrête au bord du plateau.
