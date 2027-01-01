---
id: T-034
title: Afficher les FPS en temps réel
area: engine
created: 2027-01-01
blocked_by: [T-016]
---

## Contexte

Le moteur dessine en continu, mais rien n'indique à quelle fréquence. Pendant le développement, on veut voir d'un coup d'œil si l'affichage est fluide, et repérer aussitôt un changement qui le ralentit.

## Objectif

Connaître en temps réel le nombre d'images affichées par seconde (FPS) pendant qu'un jeu tourne.

## Critères de validation

- Le nombre de FPS est visible pendant le jeu et se met à jour régulièrement, en restant lisible.
- Sur un écran à 60 Hz, il indique environ 60, et il baisse lorsque l'affichage est volontairement ralenti. Ce ralentissement d'essai n'est pas conservé.
- L'affichage peut être activé ou désactivé, et un joueur ne le voit pas par défaut.
- La mesure est faite par le moteur et fonctionne pour tous les jeux, sans code propre au Snake.
- Le calcul est couvert par des tests, sans fenêtre ni attente réelle.

## Notes

Avec la synchronisation verticale, les FPS plafonnent à la fréquence de l'écran : ils révèlent un ralentissement, mais pas la marge restante. Le temps de calcul d'une image, qui mesure cette marge, fait l'objet de [T-031](T-031-measure-frame-time.md).

À cadrer :

- **L'emplacement** : le titre de la fenêtre est possible dès maintenant. Un affichage par-dessus l'image demanderait d'attendre le texte (T-027).
- **L'activation** : une touche, une variable d'environnement ou la version de développement seulement.
- **Le calcul** : la durée sur laquelle faire la moyenne, et l'intérêt d'afficher aussi l'image la plus lente, car une moyenne masque les saccades.

## Suivi

### 2027-01-01 19:00 — Claude

Choix validés au cadrage :

- **Emplacement** : le titre de la fenêtre, en attendant que le moteur sache afficher du texte (T-027).
- **Activation** : la variable d'environnement `GLEIPNIR_FPS=1`, définie dans le profil VS Code « Snake ». Une touche pourra s'y ajouter après T-018.
- **Calcul** : sur une demi-seconde, le nombre d'images par seconde et le plus long délai entre deux images, car une moyenne masque les saccades. Le temps passé fenêtre réduite n'est pas compté.
- **Code** : calcul dans `frame_rate.rs`, qui reçoit les durées pour être testable sans attente.
