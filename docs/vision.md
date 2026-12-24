# Vision

## Le projet

Gleipnir est un moteur de jeu 3D construit progressivement, à travers une série de petits jeux. Il ne s'agit pas de produire un moteur générique, mais de maîtriser une technologie et ses choix d'architecture, d'acquérir une véritable expérience de production et, à terme, de disposer d'un outil capable de porter un jeu original plus ambitieux.

C'est un projet personnel, mené en parallèle d'une activité professionnelle de développeur, et réalisé principalement avec Claude Code. Le plaisir de concevoir la technologie en fait partie intégrante : le chemin compte autant que la destination.

Le projet est aussi l'occasion d'expérimenter une manière de travailler, où la documentation, l'organisation des tâches et la collaboration avec l'IA évoluent en même temps que le moteur et les jeux.

## Identité technique et artistique

Gleipnir est un moteur **nativement 3D** dès sa première version. Les jeux 2D ou 2.5D ne sont pas des cas à part : ce sont des scènes 3D vues sous un angle particulier, par exemple avec une caméra orthographique. Cela évite de maintenir deux moteurs en un.

L'identité visuelle repose sur un contraste. D'un côté, une direction artistique volontairement simple et stylisée : géométrie low-poly, textures basse résolution ou pixelisées. De l'autre, un **éclairage dynamique sophistiqué** et physiquement crédible, qui donne de la profondeur et de l'atmosphère à ces modèles simples. Valheim illustre bien cette intention, sans être un modèle à reproduire. À terme, ombres dynamiques, brouillard volumétrique, météo ou matériaux réactifs à la lumière pourront être explorés, selon les besoins réels des jeux.

Cette identité va de pair avec une exigence de **sobriété** : obtenir le meilleur résultat visuel et ludique pour chaque unité de calcul consommée, dans l'esprit des premiers jeux d'id Software. Plutôt que d'accumuler les détails, le moteur concentre ses ressources sur les effets qui comptent vraiment à l'œil.

## Ce que le projet n'est pas

Pour garder le cap, il est utile de dire clairement ce que Gleipnir ne cherche pas à être :

- un concurrent de Unity, Unreal ou Godot ;
- un jeu commercial à court terme ;
- un moteur universel, compatible avec toutes les plateformes, toutes les API graphiques et tous les genres de jeux ;
- un outil de modélisation 3D, rôle que Blender remplit très bien.

Ces limites ne sont pas des renoncements, mais des choix qui permettent de concentrer l'effort sur ce qui fait la spécificité du projet.

## Trajectoire

Le projet commence par une série de petits jeux inspirés de concepts connus et volontairement simplifiés, à commencer par un Snake en 3D. Chacun apporte au moteur les fonctionnalités dont il a besoin : le premier pose la fenêtre, la boucle de jeu et le rendu élémentaire, les suivants ajoutent progressivement collisions, audio, animations, éclairage ou physique.

Une fois ces bases éprouvées viendront des prototypes 3D plus avancés, centrés sur l'éclairage, l'atmosphère et l'optimisation. À plus long terme, quand le moteur aura atteint une maturité suffisante, il pourra servir de socle à un jeu original.

Aucune échéance n'est fixée. Le rythme dépend du temps réellement disponible et de l'apprentissage nécessaire, et la trajectoire elle-même pourra être ajustée à la lumière des rétrospectives.
