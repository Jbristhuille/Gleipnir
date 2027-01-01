---
id: T-037
title: Définir le processus de QA
area: workflow
created: 2027-01-01
blocked_by: [T-032]
---

## Contexte

Les règles du Snake sont bien couvertes par des tests automatiques. Le reste repose sur des vérifications faites au cas par cas :

- L'affichage se contrôle à l'œil, parfois avec des scripts jetables dont rien n'est conservé.
- Les essais de l'humain suivent une liste différente à chaque ticket, et portent surtout sur les cas nominaux.
- Les tests et `clippy` sont lancés à la main : rien ne garantit qu'ils l'ont été avant un push.

Cela suffit pour le Snake. Avec des jeux plus gros et un moteur partagé entre eux, une régression passerait plus facilement inaperçue.

## Objectif

Décider comment on s'assure qu'un changement ne casse rien, et qui vérifie quoi : les tests, Claude ou l'humain.

## Critères de validation

- Le [workflow](../../docs/workflow.md) indique ce qui est vérifié automatiquement, ce qui l'est à la main, et à quel moment.
- Les cas limites à essayer à la main sont faciles à retrouver, sans être réinventés à chaque ticket.
- Le processus a été essayé sur le Snake, et l'effort demandé reste proportionné à la taille du changement.
- Les outils jugés nécessaires font l'objet de tickets séparés.

## Notes

À traiter de préférence après la rétrospective du Snake, qui dira ce qui a réellement manqué.

Pistes à discuter au cadrage, sans engagement :

- **Vérification automatique** des tests, de `clippy` et de la mise en forme à chaque push, par exemple avec GitHub Actions.
- **Liste d'essais** propre à chaque jeu, cas limites compris : redimensionnement, perte du focus, touches simultanées, partie longue.
- **Captures d'écran** produites par une commande, pour contrôler l'affichage ou le comparer à une référence.
- **Situations préparées**, pour atteindre directement un moment rare comme la victoire.
- **Performance** : refaire ou non la mesure de [référence](../../docs/performance.md) à chaque évolution du moteur.
