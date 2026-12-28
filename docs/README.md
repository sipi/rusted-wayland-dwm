# Documents de conception

Cinq documents décrivent le projet rwdwm, de l'intention jusqu'à la planification.
Ils se lient dans cet ordre : la **spécification** définit ce que le logiciel doit
faire, la **recherche** et les **contraintes** justifient les choix techniques,
l'**architecture** décrit comment le code est organisé, et la **planification**
précise la marche à suivre pour passer de l'architecture à une machine réelle.

| # | Document | Contenu |
|---|----------|---------|
| 1 | [Spécifications fonctionnelles](01-specifications-fonctionnelles.md) | Ce que rwdwm doit faire : tags, dispositions, barre, focus, multi-moniteurs, raccourcis. Le périmètre de la v0.1. |
| 2 | [Recherche documentaire](02-recherche-documentaire.md) | Étude des modèles existants (dwm, dwl, sway, …) et des mécanismes Wayland exploités. |
| 3 | [Contraintes techniques](03-contraintes-techniques.md) | Les limites matérielles, de protocole et de portabilité qui guident les choix. |
| 4 | [Architecture et spécifications techniques](04-architecture-specifications-techniques.md) | La décomposition en deux crates, le flux « modèle → synchronisation », les types et les protocoles. |
| 5 | [Planification](05-planification.md) | Les lots de travail (L0 à L7), le tableau d'avancement et la recette manuelle des backends matériels. |

## Comment lire

- **Pour comprendre le projet** : commencez par le [README](../README.md), puis le document 1, puis le document 4.
- **Pour contribuer au code** : le document 4 est la référence ; les modules y sont décortiqués.
- **Pour passer à une machine réelle** : le document 5, section *Recette manuelle des backends matériels*, et le script [`tools/recette.sh`](../tools/recette.sh).
