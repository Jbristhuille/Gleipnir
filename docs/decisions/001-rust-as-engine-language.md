# Rust comme langage du moteur

Décision validée le 2026-12-24, dans le cadre du ticket T-001.

## Contexte

Le moteur a besoin d'un langage qui permette de contrôler finement la mémoire et le temps de calcul, puisque la performance est une exigence de conception du projet. Il doit aussi rester praticable pour une personne seule, sans expertise préalable en Rust ni en C++, qui travaille en grande partie avec une IA.

## Décision

Le moteur et les jeux sont écrits en **Rust**.

Rust offre des performances comparables à celles du C++, sans ramasse-miettes, tout en détectant à la compilation la plupart des erreurs de mémoire et d'accès concurrents. Ses messages d'erreur, particulièrement explicites, aident à apprendre le langage. Ils servent aussi de filet de sécurité sur du code écrit avec Claude, même s'ils ne détectent ni les erreurs de logique ni les erreurs de rendu. Enfin, Cargo réunit la compilation, les tests et la gestion des dépendances, dont il fige les versions : c'est utile pour qu'un ancien jeu reste compilable.

## Options écartées

Le **C++** est la référence du domaine et dispose des ressources les plus nombreuses, mais sa chaîne de compilation est plus lourde et ses erreurs de mémoire peuvent passer inaperçues. Son principal attrait aurait été une expertise existante, qui n'est pas présente ici. Le **C#** est productif, mais son ramasse-miettes demande une vigilance constante pour garder un temps de frame régulier. **Zig** est séduisant par sa simplicité, mais le langage n'est pas encore stabilisé, ce qui est risqué pour un projet de plusieurs années.

## Conséquences

L'apprentissage sera exigeant et la compilation parfois lente. Le système de propriété de Rust s'accommode mal d'objets qui se référencent tous entre eux, un schéma courant dans les jeux. On privilégiera donc, dès le Snake, des données rangées dans des tableaux et désignées par des identifiants.

## Réévaluation

Changer de langage reviendrait à réécrire le moteur. La question ne se reposerait que si Rust freinait durablement l'avancement des jeux, ce que les rétrospectives permettront de constater.
