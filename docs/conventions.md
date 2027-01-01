# Conventions

Règles communes à tout le dépôt, pour l'humain comme pour l'IA.

## Langue

| Élément | Langue |
|---|---|
| Code, identifiants, noms de fichiers et de dossiers | Anglais |
| Messages de commit | Anglais |
| Documentation, tickets, décisions, rétrospectives | Français |

## Commits

- Format [Conventional Commits](https://www.conventionalcommits.org/) : `type(scope optionnel): description`.
  - Types courants : `feat`, `fix`, `docs`, `refactor`, `perf`, `test`, `chore`.
  - Exemple : `docs: add project conventions`.
- Un commit = un changement cohérent et atomique.
- Un commit lié à un ticket se termine par son identifiant entre parenthèses : `feat(engine): open window (T-003)`.
- Un commit réalisé avec Claude se termine par la ligne `Co-Authored-By: Claude ...`.
- Claude ne commit ni ne pousse sans validation humaine explicite, pour chaque commit. Seule exception : le commit d'[ouverture d'un ticket](workflow.md#la-boucle-de-travail).

## Secrets et données privées

Le dépôt est **public**.

- Aucun secret (clé API, jeton, mot de passe) dans le dépôt, les tickets ou les logs.
- Aucune donnée personnelle ou financière.
- Les notes de travail privées vont dans `_notes/`, ignoré par Git. Elles peuvent servir de contexte, mais ne sont jamais recopiées telles quelles dans un fichier versionné.

## Licence

- Code : [MIT](../LICENSE).
- Polices : chacune garde sa licence d'origine, dont le texte est placé à côté du fichier. Cette licence doit permettre la distribution dans un dépôt public.
- Icônes des jeux : MIT, comme le code.
- Autres assets (modèles, textures, sons) : à définir avant l'ajout des premiers.
