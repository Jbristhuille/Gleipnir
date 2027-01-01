# Snake

Le Snake est le premier jeu de Gleipnir. Il reprend les règles du classique, sur un plateau plat affiché en 3D. Son rôle est de donner au moteur ses premières briques : une fenêtre, une boucle de jeu, des entrées, un rendu élémentaire et du texte. Ce document décrit ce que contient le jeu terminé, et ce qui permet de dire qu'il l'est.

## Plateau et déplacement

Le jeu se déroule sur une grille carrée de 16 × 16 cases. Le serpent commence près du centre, long de trois cases et tourné vers la droite.

Les règles s'appliquent case par case, mais le serpent glisse à l'écran d'une case à la suivante grâce à l'interpolation prévue par l'[architecture](../architecture.md#interpolation). Il avance de 8 cases par seconde en début de partie, puis gagne 0,2 case par seconde à chaque nourriture mangée. Il atteint ainsi son plafond de 12 cases par seconde à la vingtième.

## Règles

Une seule nourriture est présente à la fois, placée au hasard sur une case libre. La manger rapporte un point, allonge le serpent d'une case et fait apparaître la suivante.

La partie est perdue si la tête sort du plateau ou touche le corps. Il y a une exception : la tête peut entrer dans la case que la queue libère au même moment, car le joueur voit cette case se vider. La partie est gagnée lorsque le serpent occupe toute la grille et qu'il ne reste plus de case où placer de la nourriture.

## Contrôles

Le jeu se joue uniquement au clavier. Les flèches et les touches ZQSD fonctionnent en même temps. Ces dernières sont repérées par leur position physique, ce qui donne WASD sur un clavier QWERTY sans aucun réglage.

| Touche | Action |
|---|---|
| Flèches ou ZQSD | Diriger le serpent |
| Entrée | Commencer une partie, ou rejouer |
| Espace | Mettre en pause, reprendre |
| Échap | Quitter le jeu |

Les directions sont absolues : « haut » va toujours vers le haut de l'écran. Un demi-tour est ignoré, car le serpent se mordrait aussitôt. Les appuis rapprochés sont mémorisés, deux au maximum, puis appliqués à raison d'un par case : un virage serré tapé rapidement est respecté, sans que le serpent paraisse réagir en retard.

Un virage demandé un peu trop tard, juste après que le serpent a quitté une case tout droit, s'applique encore à cette case. Cette tolérance dure 35 ms, quelle que soit la vitesse, et peut sauver de justesse d'un mur ou du corps.

## Caméra

La caméra est orthographique et fixe. Elle voit le plateau de face, inclinée de 60° au-dessus de l'horizon : le relief est visible, et les directions du clavier correspondent à celles de l'écran. Le plateau reste centré et entièrement visible quelles que soient les dimensions de la fenêtre, avec des marges si nécessaire.

## Style visuel

Le jeu est entièrement fait de cubes, étirés si besoin. Le serpent en compte un par case, avec une tête un peu plus grosse, et la nourriture est un cube plus petit : 0,8 case pour le corps, 0,95 pour la tête et 0,5 pour la nourriture. Le plateau est un damier discret, entouré d'une bordure en relief qui signale que les bords sont mortels.

Les couleurs sont unies : fond sombre, serpent vert à la tête plus claire, nourriture rouge orangé. Les côtés des cubes sont plus sombres que le dessus, ce qui suffit à montrer leur relief. Il n'y a ni éclairage ni ombres portées.

## Interface

L'interface se superpose au plateau, qui reste visible derrière elle. Elle est entièrement textuelle, avec une seule police en trois tailles : les messages, le score et le rappel des contrôles.

| Moment | Affichage |
|---|---|
| Accueil | Le titre du jeu |
| En jeu | Le score, en haut à gauche |
| Pause | « PAUSE » et le score |
| Fin de partie | « PERDU » ou « GAGNÉ » et le score final |

Hors d'une partie en cours, le plateau est assombri pour que le message reste lisible, même sur un serpent qui remplit la grille. Une défaite s'annonce environ 0,1 seconde après le choc : jusque-là, un virage de dernière instant peut encore l'éviter.

Une ligne discrète rappelle les contrôles en bas de l'écran. Elle est identique et présente en permanence, à tous les moments du jeu.

La partie se met en pause d'elle-même si la fenêtre perd le focus. Elle ne reprend que lorsque le joueur le demande.

## Hors périmètre

Cette version ne contient ni son ni musique. Elle n'enregistre rien sur le disque, donc pas de meilleur score. Elle ne propose ni options, ni niveaux de difficulté, ni touches configurables, et ne gère ni la souris, ni la manette, ni le multijoueur.

Les règles n'incluent pas d'obstacles, de bonus ou d'autres types de nourriture. Le rendu se passe d'éclairage, d'ombres, de particules, d'effets et de textures, à l'exception de ce que l'affichage du texte pourrait demander.

## Besoins pour le moteur

Le Snake demande au moteur d'ouvrir une fenêtre redimensionnable et de signaler la perte du focus, de faire tourner la boucle de jeu à pas fixe avec interpolation, et de transmettre les appuis de touches selon leur position physique.

Côté rendu, il lui faut une caméra orthographique et des cubes affichables à différentes tailles et couleurs. Il doit aussi pouvoir superposer du texte à l'image, accents compris. wgpu n'en fournit pas : la solution retenue est décrite dans une [décision](../decisions/006-fontdue-for-text.md). Enfin, il doit permettre de mesurer le temps de calcul d'une image.

## Quand le jeu est terminé

Le Snake est terminé lorsque toutes les conditions suivantes sont réunies :

- Une partie se joue de l'accueil à la défaite, puis se relance sans redémarrer le programme.
- Toutes les règles décrites ici sont en place et couvertes par des tests automatiques, y compris la victoire, difficile à atteindre en jouant.
- Le mouvement est fluide, et le plateau comme les textes restent lisibles lorsque la fenêtre est redimensionnée.
- Le temps de calcul d'une image a été mesuré et noté, comme première référence de performance.
