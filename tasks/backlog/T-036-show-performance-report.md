---
id: T-036
title: Consulter les mesures de performance dans un rapport
area: tools
created: 2027-01-01
blocked_by: [T-031]
---

## Contexte

Le moteur sait enregistrer le temps de calcul de chaque image, comme décrit dans la page [Performance](../../docs/performance.md). Le résultat est un fichier CSV et un résumé de quelques lignes : pour voir l'évolution des temps ou retrouver une saccade, il faut passer par un tableur.

## Objectif

Afficher un enregistrement sous une forme lisible d'un coup d'œil, avec un outil dans l'esprit de l'[outil de visualisation](../../docs/tools/viewer.md).

## Critères de validation

- Un graphique montre les temps CPU et GPU au fil de la partie, avec la limite de 16,7 ms comme repère.
- Les images les plus lentes se repèrent facilement, avec l'instant où elles ont eu lieu.
- La médiane, le « 99 % sous » et le maximum sont affichés, et correspondent au résumé du moteur.
- Un enregistrement d'une heure reste consultable sans lenteur gênante.
- L'outil est facultatif : les mesures se font et se lisent toujours sans lui.

## Notes

À préciser au cadrage :

- **L'emplacement** : une page de l'outil de visualisation existant, ou un outil séparé.
- **Le choix du fichier** : toujours `target/profile.csv`, ou un fichier au choix.
- **La comparaison** de deux enregistrements, pour juger de l'effet d'une modification : utile dès le départ, ou à garder pour plus tard.
