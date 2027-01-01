# Performance

Cette page explique comment mesurer le temps de calcul d'une image, et garde les résultats de référence. Ils servent de point de comparaison : si une modification ralentit le moteur, l'écart se voit. Les raisons de mesurer plutôt que de deviner sont dans les [principes](principles.md#la-performance-dès-la-conception).

## Ce qui est mesuré

| Mesure | Contenu |
|---|---|
| CPU | Les mises à jour du jeu et la préparation de l'image, sans l'attente de l'écran |
| GPU | Le dessin de l'image par la carte graphique |

Les deux travaillent en parallèle : c'est le plus lent qui limite le nombre d'images par seconde. Sur un écran à 60 Hz, chacun dispose de 16,7 ms.

Le résumé donne trois valeurs. La **médiane** représente une image ordinaire. « **99 % sous** » et le **maximum** révèlent les saccades, qu'une moyenne masquerait.

## Faire une mesure

1. Brancher l'ordinateur et fermer les programmes gourmands.
2. Lancer `$env:GLEIPNIR_PROFILE='target/profile.csv'; cargo run -p snake --release`.
3. Rester environ 10 secondes dans la situation à mesurer, sans toucher à la fenêtre.
4. Quitter avec Échap. Le résumé s'affiche dans le terminal.
5. Recommencer deux fois, et retenir la série dont la médiane CPU est au milieu.
6. Arrêter l'enregistrement avec `$env:GLEIPNIR_PROFILE=''`.

Depuis VS Code, le profil « [Snake (measure performance)](setup.md#lancer-et-déboguer-depuis-vs-code) » remplace les étapes 2 et 6.

Le fichier contient une ligne par image : l'instant en secondes, puis les temps CPU et GPU en millisecondes. Il s'ouvre dans un tableur, pour en tirer un graphique par exemple. Il est remplacé à chaque lancement, et pèse environ 5 Mo par heure à 60 images par seconde.

## Limites

- Une carte graphique peu sollicitée réduit sa fréquence : son temps paraît plus long qu'il ne le serait à pleine charge.
- Le temps CPU varie d'un lancement à l'autre, d'environ 10 % sur la référence ci-dessous. Un écart plus faible ne prouve rien.
- Deux mesures ne se comparent que sur la même machine, avec la même taille de fenêtre.
- Toutes les cartes ne savent pas se mesurer. Le résumé indique alors « non mesuré ».

## Références

### Snake, 2027-01-01

À l'écran d'accueil, avec un serpent de 3 cases, dans une fenêtre de 1280 × 720, en version optimisée.

| | Médiane | 99 % sous | Maximum |
|---|---|---|---|
| CPU | 0,202 ms | 0,325 ms | 0,646 ms |
| GPU | 0,013 ms | 0,015 ms | 0,022 ms |

Machine : AMD Ryzen 7 3800X, NVIDIA GeForce RTX 4060, 32 Go de mémoire, Windows 11.

Le Snake utilise environ 1 % du temps disponible à 60 images par seconde. Il n'y a rien à optimiser.
