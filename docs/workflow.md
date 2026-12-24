# Workflow

Ce document décrit la manière dont le travail est organisé et mené sur Gleipnir, par l'humain comme par Claude. Il s'agit d'une **version 0** : volontairement minimale, entièrement manuelle et destinée à évoluer à partir des difficultés réellement rencontrées. Aucun outil n'est nécessaire pour l'appliquer, un éditeur de texte et Git suffisent.

## Le cycle d'une tâche

Tout commence par un **besoin concret**, le plus souvent issu d'un jeu en cours : une fonctionnalité qui manque au moteur, un défaut à corriger, une mesure à réaliser, une amélioration de la documentation ou de la méthode. Ce besoin est consigné dans un ticket, rangé dans le backlog.

Lorsqu'on décide de traiter un ticket, il passe dans les tâches actives. Avant de se lancer, on s'assure que l'objectif et les critères de validation sont clairs ; si la tâche implique une décision structurante (choix d'une bibliothèque, changement d'architecture), cette décision est discutée et validée par l'humain avant l'implémentation. On évite d'avoir plus d'une ou deux tâches actives à la fois, pour garder le travail lisible.

La réalisation se fait avec Claude ou à la main, par petits commits atomiques. Chaque commit fait référence au ticket concerné, selon le format décrit dans les [conventions](conventions.md), ce qui permet de retrouver tout l'historique d'une tâche avec `git log --grep T-001`.

Une fois le travail terminé, on vérifie les critères de validation : tests, mesures ou observation directe du résultat selon les cas. Les connaissances durables produites pendant la tâche (une décision, une règle, un fonctionnement à connaître) sont reportées dans la documentation, car le ticket n'a pas vocation à rester la référence. Le ticket est enfin déplacé dans les tâches terminées.

## Proportionner l'effort

Toutes les modifications ne méritent pas un ticket. Une correction de faute de frappe, un ajustement mineur ou une modification évidente peuvent être faits directement, avec un simple commit. Un ticket devient utile dès qu'il y a un objectif à préciser, une décision à prendre, des critères de réussite à vérifier ou un travail qui s'étale sur plusieurs sessions.

## Les rôles de l'humain et de Claude

Claude peut proposer des tâches, rédiger les tickets, implémenter, tester et mettre à jour la documentation. L'humain reste décisionnaire : il valide les décisions importantes et chaque commit avant sa création, et se charge lui-même de pousser vers GitHub.

Le workflow est conçu pour que l'humain puisse tout faire seul : chaque étape repose sur des fichiers texte et des commandes Git ordinaires.

## Les tickets

### Emplacement et états

Les tickets sont des fichiers Markdown rangés dans le dossier `tasks/`, à la racine du dépôt. L'état d'un ticket est donné par le dossier qui le contient :

| Dossier | État |
|---|---|
| `tasks/backlog/` | Besoin identifié, pas encore commencé |
| `tasks/active/` | En cours de réalisation |
| `tasks/done/` | Terminé et validé |

Changer l'état d'un ticket revient donc à déplacer son fichier, de préférence avec `git mv` pour conserver l'historique. Ce choix rend l'avancement visible d'un coup d'œil dans n'importe quel explorateur de fichiers. Son inconvénient est qu'un déplacement peut casser les liens pointant vers le ticket : il faut les vérifier lors du déplacement.

### Identifiant et nom de fichier

Chaque ticket reçoit un identifiant unique et définitif, de la forme `T-001`, `T-002`, etc. La numérotation est globale à tout le dépôt. Pour attribuer un nouvel identifiant, on prend le numéro le plus élevé existant, tous dossiers confondus, et on l'incrémente.

Le nom du fichier associe l'identifiant à un court résumé en anglais, en minuscules et séparé par des tirets : `T-001-open-snake-window.md`. L'identifiant ne change jamais, même si le ticket est renommé ou déplacé.

### Contenu

Un ticket commence par quelques métadonnées en YAML, suivies d'une description en français. Le modèle à copier se trouve dans [tasks/TEMPLATE.md](../tasks/TEMPLATE.md).

Les métadonnées se limitent à l'identifiant, au titre, au domaine concerné (par exemple `engine`, `snake`, `docs` ou `workflow`) et à la date de création. Le corps du ticket décrit le contexte, l'objectif et surtout les **critères de validation**, qui permettent de savoir sans ambiguïté quand la tâche est terminée.

Ce format est volontairement minimal. D'autres champs (dépendances, version cible, priorité) pourront être ajoutés lorsqu'un besoin réel se présentera.

## Rétrospectives

À la fin de chaque jeu, une courte rétrospective fait le point : ce qui a été appris, ce qui a bien fonctionné, les frictions rencontrées par l'humain ou par Claude, et ce qu'il faudrait simplifier ou améliorer. Les améliorations jugées utiles deviennent des tickets. Le format et l'emplacement des rétrospectives seront définis lors de la première d'entre elles.

## Faire évoluer le workflow

Ce workflow est un produit à part entière, au même titre que le moteur et les jeux. Toute étape peut être modifiée, simplifiée ou supprimée si elle n'apporte pas de bénéfice concret. Les évolutions sont proposées, validées par l'humain, puis versionnées comme n'importe quel autre changement.
