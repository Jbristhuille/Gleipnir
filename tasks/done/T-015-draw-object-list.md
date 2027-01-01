---
id: T-015
title: Afficher une liste d'objets
area: engine
created: 2026-12-31
blocked_by: [T-014]
---

## Contexte

À chaque image, le jeu [décrit ce qu'il faut afficher](../../docs/architecture.md#décrire-limage) : une liste d'objets, avec leur forme, leur position, leur taille et leur couleur. Le moteur ne conserve pas de scène.

## Objectif

Permettre au jeu de fournir la liste des objets à afficher et la caméra qui les cadre.

## Critères de validation

- Le Snake affiche une grille de 16 × 16 cubes et quelques cubes posés dessus, de tailles et de couleurs différentes.
- Cette liste et la caméra sont décrites par le jeu, sans aucune notion propre au Snake dans le moteur.
- Le plateau reste centré et entièrement visible dans une fenêtre large, haute ou petite, avec des marges si nécessaire.
- Le calcul du cadrage est couvert par des tests.

## Notes

La seule forme disponible est le cube, la sphère arrivant avec T-023. À cadrer : l'interface de dessin proposée au jeu, et la manière d'envoyer les objets à la carte graphique en peu d'ordres de dessin.

## Suivi

### 2027-01-01 18:29 — Claude

Choix validés au cadrage :

- **Interface** : le jeu implémente le trait `Game`, dont la fonction `draw` remplit une `Scene` (caméra et objets). Le moteur la vide avant chaque image. Les couleurs s'écrivent en sRGB, comme dans un logiciel de dessin. T-016 ajoutera la mise à jour au trait.
- **Cadrage** : le jeu indique une zone à garder visible, une boîte centrée sur la cible de la caméra. Le moteur choisit l'échelle pour qu'elle tienne dans la fenêtre, avec des marges si nécessaire.
- **Envoi à la carte graphique** : par instanciation, avec un seul ordre de dessin pour tous les cubes.
- **Couleurs des faces** : en attendant les lumières (T-024), le dessus garde la couleur pleine et les côtés sont assombris.
- **Code** : `scene.rs` sans wgpu, et le dessin des objets dans `renderer/objects.rs`, sous-module du rendu. Le Snake dépend directement de glam, dont la version est fixée dans le `Cargo.toml` racine.
- **Tests** : cadrage, couleurs et plateau du Snake. Le rendu lui-même se contrôle par captures.
