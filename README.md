# adventOfCode

[https://adventofcode.com/2026](https://adventofcode.com/2026)

1 challenge de programmation par jour jusqu'à Noël : codé en Rust à la main pour travailler la logique algorithmique puis corrigée par Claude

Selon Eric Wastl, créateur de l'_Advent of code_ : 
> [C'est] un calendrier de l'Avent proposant de petites énigmes de programmation adaptées à différents niveaux de compétence, que l'on peut résoudre dans le langage de programmation de son choix. Les utilisateurs s'en servent pour se préparer à des entretiens d'embauche, dans le cadre de formations en entreprise, pour des travaux universitaires, comme exercices d'entraînement, pour des concours de rapidité ou encore pour se lancer des défis les uns aux autres.

## Jour 1 : identifiants les plus fréquents
On reçoit une liste d'identifiants (un par ligne) et il faut trouver les trois qui apparaissent le plus souvent. Le résultat attendu est le produit de ces trois identifiants (186276 pour l'exemple : 76 × 57 × 43).

```
lire le fichier en texte
parser chaque ligne en entier → liste d'IDscompteur ← table de hachage vide
pour chaque id dans la liste:
    si id est déjà dans compteur:
        compteur[id] ← compteur[id] + 1
    sinon:
        compteur[id] ← 1paires ← toutes les paires (id, nombre) du compteur
trier les paires par occurrences décroissantes

top3 ← les 3 premiers ids de paires
résultat ← top3[0] × top3[1] × top3[2]
```

Version optimisée

```
compteur ← table de hachage vide
pour chaque ligne du fichier:
    id ← parser(ligne)
    compteur[id] ← compteur[id] + 1     // accès unique

top3 ← tableau de 3 entrées (nombre=0, id=0)
pour chaque (id, nombre) dans compteur:
    si nombre > top3[2].nombre:
        insérer (nombre, id) à sa bonne place dans top3
        (décaler les entrées plus faibles, éjecter la dernière)

résultat ← top3[0].id × top3[1].id × top3[2].id
```
