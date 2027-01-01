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

## Suivi

### 2027-01-01 18:41 — Claude

Choix validés au cadrage :

- **Interface** : le trait `Game` contient `new`, `update` et `draw`. Le moteur crée le jeu une fois la fenêtre ouverte. `update` ne reçoit pas de durée : le moteur fournit la constante `UPDATE_SECONDS`.
- **Horloge** : `clock.rs` reçoit le temps écoulé au lieu de le mesurer, pour être testable sans attente.
- **Limite de rattrapage** : 0,1 seconde, soit 6 mises à jour. Le retard en trop est abandonné. En contrepartie, le jeu ralentit sous 10 images par seconde.
- **Affichage** : en continu, au rythme de l'écran. Fenêtre réduite, le jeu n'est ni dessiné ni mis à jour.
- **Essai** : dans le Snake, un cube fait des allers-retours sur le plateau.
