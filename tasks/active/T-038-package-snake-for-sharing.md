---
id: T-038
title: Préparer une version partageable du Snake
area: snake
created: 2027-01-01
blocked_by: [T-032]
---

## Contexte

Le Snake est terminé, mais il n'a tourné que sur la machine de développement. L'exécutable optimisé contient déjà la police, et pourrait presque être envoyé tel quel. Il a cependant plusieurs défauts :

- Il dépend de `VCRUNTIME140.dll`, absente de certains PC : le jeu n'y démarrerait pas.
- Il ouvre une console derrière la fenêtre du jeu.
- Il contient des chemins de la machine qui l'a compilé, avec le nom d'utilisateur Windows.

## Objectif

Pouvoir donner le jeu à quelqu'un qui n'a aucun outil de développement, et qu'il y joue sans aide.

## Critères de validation

- Une commande documentée produit un fichier zip prêt à partager.
- Le jeu démarre sur un autre PC sous Windows, sans rien installer et sans console.
- Une erreur au démarrage reste visible pour le joueur, et le résumé des [mesures de performance](../../docs/performance.md) reste accessible au développeur.
- L'exécutable ne contient aucun chemin personnel.
- Le zip contient les licences du projet, de la police et des bibliothèques qui l'exigent.
- La documentation prévient de l'avertissement de Windows et explique comment le passer.

## Notes

À faire avant le tag `snake-v1.0`, pour qu'il corresponde à la version distribuée.

L'exécutable n'est pas signé : Windows affichera probablement un avertissement après un téléchargement. Un certificat est payant et n'est pas prévu ici, tant que le jeu ne s'adresse qu'à quelques testeurs.

À préciser au cadrage :

- **Le lieu de partage** : une « release » GitHub, ou l'envoi direct du fichier.
- **La forme de la commande** : un script du dossier `tools/`, ou une simple suite de commandes documentée. Elle devrait pouvoir servir aux prochains jeux.
- **L'icône** du programme, facultative.
- **Les systèmes** : Windows seulement, sauf besoin réel.
