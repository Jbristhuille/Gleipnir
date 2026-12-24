# winit pour le fenêtrage et les entrées

Décision validée le 2026-12-24, dans le cadre du ticket T-001.

## Contexte

Le moteur doit ouvrir une fenêtre, réagir à son redimensionnement et à sa fermeture, et recevoir les entrées du clavier et de la souris. wgpu ne s'en charge pas : il a seulement besoin d'une fenêtre où afficher l'image.

Le projet souhaite par ailleurs rester ouvert à plusieurs systèmes d'exploitation, sans y consacrer beaucoup d'effort pour l'instant.

## Décision

Le moteur utilise **winit**, une bibliothèque écrite en Rust, couramment associée à wgpu et disponible sous Windows, Linux et macOS.

**Windows est la plateforme prioritaire**, et la seule testée dans un premier temps. Linux et macOS restent des cibles possibles : on évite le code propre à Windows lorsqu'une solution portable existe, sans aller au-delà. Rien ne garantit donc que le moteur y fonctionne tant qu'il n'y a pas été essayé. Le mobile, le web et les consoles ne sont pas visés.

## Options écartées

Un **fenêtrage maison** serait raisonnable sous Windows seul, mais demanderait une implémentation distincte pour chaque système, avec des cas pénibles comme les dispositions de clavier ou la densité des écrans. Le gain de performance serait négligeable, et les [principes](../principles.md) admettent de déléguer ce type de brique. Le sujet peut toujours faire l'objet d'un prototype à part.

**SDL3** est éprouvé et gère aussi les manettes et l'audio, mais c'est une bibliothèque en C, plus lourde à intégrer, dont le Snake n'exploiterait pas les atouts. **GLFW**, également en C, n'apporte pas d'avantage net sur winit.

## Conséquences

winit pilote la boucle principale et appelle notre code à chaque événement : la boucle de jeu devra s'y adapter. Il ne gère ni les manettes ni l'audio, pour lesquels une bibliothèque dédiée sera choisie lorsqu'un jeu en aura besoin.

Comme pour wgpu, winit reste cantonné à un seul module. Les jeux reçoivent des entrées exprimées dans les termes du moteur, sans dépendre de winit.

## Réévaluation

Le choix sera revu si winit bloque un besoin concret d'un jeu, ou si ses évolutions deviennent trop coûteuses à suivre. Son isolement doit permettre de le remplacer sans toucher aux jeux.
