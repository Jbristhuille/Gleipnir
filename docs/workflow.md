# Workflow

Ce document décrit la manière dont le travail est organisé et mené sur Gleipnir, par l'humain comme par Claude. Il s'agit d'une **version 0** : volontairement minimale, entièrement manuelle et destinée à évoluer à partir des difficultés réellement rencontrées. Aucun outil n'est nécessaire pour l'appliquer, un éditeur de texte et Git suffisent.

## La boucle de travail

| Étape | Ce qu'on y fait | Ce que l'humain décide |
|---|---|---|
| Besoin | L'humain exprime une demande, notée dans un ticket du backlog, même vague | Ce qui devient une demande |
| Cadrage | Le ticket passe dans les tâches actives ; on précise l'objectif, les critères et la manière de faire | Les choix, puis le [ticket prêt](#reconnaître-un-ticket-prêt) |
| Découpage | Si le ticket est trop gros, on en tire des [tickets plus petits](#dépendances-entre-tickets) | La liste des tickets et leur ordre |
| Réalisation | On avance par petits commits, qui [citent le ticket](conventions.md#commits) | Les détails d'implémentation et chaque commit |
| Vérification | Claude lance les tests et contrôle chaque critère, puis l'humain relit et re-teste | Si le travail est correct ou à reprendre |
| Clôture | On reporte les connaissances durables dans la documentation, puis le ticket passe dans les tâches terminées | Si le ticket est terminé |

**Demandes.** Claude peut suggérer une idée ou signaler un problème, mais ne crée un ticket que si l'humain le demande.

**Ouverture.** Le passage d'un ticket dans les tâches actives fait l'objet d'un commit à part, avant le cadrage et la réalisation. Il ne risque ainsi pas d'être mêlé au traitement du ticket. Dès que l'humain demande d'attaquer un ticket, Claude crée ce commit sans autre validation.

**Spécifications.** Elles sont dans le ticket, sans document séparé. Ce qui reste vrai après la tâche va dans la documentation.

**Implémentation.** Claude présente sa manière de faire et la fait valider avant de coder. Si un nouveau choix apparaît en cours de route, il s'arrête et demande.

**Vérification.** Claude dit ce qu'il a vérifié, ce qu'il n'a pas pu vérifier et comment re-tester. La revue de l'humain est systématique. En cas de problème, on revient à la réalisation.

**Clôture.** Elle est toujours validée à part, après le dernier commit de réalisation. Comme l'ouverture, le passage du ticket dans les tâches terminées fait l'objet de son propre commit.

On évite d'avoir plus d'une ou deux tâches actives à la fois.

## Reconnaître un ticket prêt

- **Compréhensible seul** : le ticket et les pages qu'il cite suffisent pour commencer dans une nouvelle session.
- **Vérifiable** : il a un seul objectif, et chaque critère se contrôle par un test, une mesure ou une observation.
- **Tranché** : les choix importants et la manière de faire sont validés par l'humain.
- **Non bloqué** : les tickets dont il dépend sont terminés.

On le vérifie au moment de prendre le ticket ; aucun dossier ni champ ne l'indique.

## Proportionner l'effort

Une correction évidente ou mineure se fait sans ticket, avec un simple commit. Un ticket devient utile dès qu'il y a un objectif à préciser, une décision à prendre, des critères à vérifier ou un travail sur plusieurs sessions.

Pour une petite tâche, quelques phrases suffisent dans le ticket et le cadrage tient en un échange. Les validations humaines, elles, restent les mêmes.

## Les rôles de l'humain et de Claude

Claude peut suggérer des tâches, rédiger les tickets demandés, implémenter, tester et mettre à jour la documentation. L'humain reste décisionnaire : il initie chaque demande, valide les décisions importantes, les détails d'implémentation et chaque commit avant sa création (sauf l'[ouverture](#la-boucle-de-travail) d'un ticket), et se charge lui-même de pousser vers GitHub.

Le workflow est conçu pour que l'humain puisse tout faire seul : chaque étape repose sur des fichiers texte et des commandes Git ordinaires.

## Les tickets

### Emplacement et états

Les tickets sont des fichiers Markdown rangés dans le dossier `tasks/`, à la racine du dépôt. L'état d'un ticket est donné par le dossier qui le contient :

| Dossier | État |
|---|---|
| `tasks/backlog/` | Pas encore commencé, ou en attente d'autres tickets |
| `tasks/active/` | En cours, du cadrage à la vérification |
| `tasks/done/` | Terminé et validé |

Changer l'état d'un ticket revient donc à déplacer son fichier, de préférence avec `git mv` pour conserver l'historique. Ce choix rend l'avancement visible d'un coup d'œil dans n'importe quel explorateur de fichiers. Son inconvénient est qu'un déplacement peut casser les liens pointant vers le ticket : il faut les vérifier lors du déplacement.

L'[outil de visualisation](tools/viewer.md) présente ces états sous forme de tableau. Il est facultatif.

### Identifiant et nom de fichier

Chaque ticket reçoit un identifiant unique et définitif, de la forme `T-001`, `T-002`, etc. La numérotation est globale à tout le dépôt. Pour attribuer un nouvel identifiant, on prend le numéro le plus élevé existant, tous dossiers confondus, et on l'incrémente.

Le nom du fichier associe l'identifiant à un court résumé en anglais, en minuscules et séparé par des tirets : `T-001-open-snake-window.md`. L'identifiant ne change jamais, même si le ticket est renommé ou déplacé.

### Contenu

Un ticket commence par quelques métadonnées en YAML, suivies d'une description en français. Le modèle à copier se trouve dans [tasks/TEMPLATE.md](../tasks/TEMPLATE.md).

Les métadonnées se limitent à l'identifiant, au titre, au domaine concerné (par exemple `engine`, `snake`, `docs` ou `workflow`), à la date de création et aux tickets bloquants. Le corps du ticket décrit le contexte, l'objectif et surtout les **critères de validation**, qui permettent de savoir sans ambiguïté quand la tâche est terminée.

Ce format est volontairement minimal. D'autres champs (version cible, priorité) pourront être ajoutés lorsqu'un besoin réel se présentera.

### Dépendances entre tickets

Le champ `blocked_by` liste les tickets qui doivent être terminés avant celui-ci, par exemple `blocked_by: [T-011, T-012]`. Une liste vide, `[]`, signifie que rien ne le bloque.

Une seule règle s'applique : **on ne travaille sur un ticket que si tous ceux de son `blocked_by` sont dans `tasks/done/`.** Le blocage n'est donc pas un état à tenir à jour, il se déduit de l'emplacement des fichiers. Si un blocage apparaît en cours de route, on ajoute le ticket concerné à la liste et la tâche retourne dans le backlog. Deux tickets ne peuvent pas s'attendre l'un l'autre, directement ou par l'intermédiaire d'autres tickets : s'ils sont inséparables, on les fusionne.

Le même champ sert à découper un sujet encore vague. On ouvre le ticket, on en discute, puis on en tire des tickets plus précis, ajoutés à son `blocked_by`. Le ticket d'origine retourne dans le backlog pendant qu'ils avancent. Une fois qu'ils sont terminés, on le reprend pour vérifier que son objectif est atteint, puis on le clôture ou on en tire de nouveaux tickets.

Il n'existe volontairement pas de champ distinct pour les sous-tâches. Qu'un ticket soit un morceau d'un sujet ou un simple prérequis, la conséquence est la même : l'autre attend. Si la nuance est utile, une phrase dans le ticket suffit.

Le lien est écrit uniquement dans le ticket qui attend. En l'ouvrant, on voit ainsi tout ce qui le bloque, sans risque que deux fichiers se contredisent. En contrepartie, un ticket n'indique pas ceux qu'il bloque lui-même : il faut chercher son identifiant dans `tasks/` pour les trouver.

### Suivi d'un ticket

Un ticket peut recevoir des commentaires, qui racontent le déroulement du travail : ce qui a été fait, ce qui reste à faire, un blocage, une décision. Ils permettent de reprendre une tâche plus tard sans avoir à reconstituer son histoire.

Ils sont écrits dans le ticket lui-même, dans une section « Suivi » placée à la fin et créée au premier commentaire. Tout ce qui concerne la tâche se lit ainsi au même endroit et se déplace avec elle. Chaque commentaire a pour titre la date, l'heure locale et son auteur, par exemple `### 2026-12-27 14:30 — Claude`. Son contenu est libre et court.

Un nouveau commentaire s'ajoute à la suite des autres, sans les réécrire. Si l'un d'eux est faux ou dépassé, on le corrige dans un nouveau commentaire, ce qui garde une trace fiable de ce qui était su à chaque moment.

L'usage reste volontairement souple : aucun commentaire n'est obligatoire, et Claude en écrit lorsque l'humain le demande. Des règles plus précises pourront être posées si l'expérience en montre le besoin. Les commentaires ne remplacent pas la documentation, où sont reportées les connaissances durables.

## Rétrospectives

À la fin de chaque jeu, une courte rétrospective fait le point : ce qui a été appris, ce qui a bien fonctionné, les frictions rencontrées par l'humain ou par Claude, et ce qu'il faudrait simplifier ou améliorer. Les améliorations jugées utiles deviennent des tickets. Chaque rétrospective tient en une page, dans `docs/retrospectives/`, à raison d'un fichier par jeu. Elle ne demande pas de ticket : Claude prépare les faits tirés de l'historique, l'humain donne son ressenti, puis relit la page. La première est celle du [Snake](retrospectives/snake.md).

## Faire évoluer le workflow

Ce workflow est un produit à part entière, au même titre que le moteur et les jeux. Toute étape peut être modifiée, simplifiée ou supprimée si elle n'apporte pas de bénéfice concret. Les évolutions sont proposées, validées par l'humain, puis versionnées comme n'importe quel autre changement.
