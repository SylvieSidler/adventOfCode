# adventOfCode

[https://adventofcode.com/2026](https://adventofcode.com/2026)

1 challenge par jour jusqu'à Noël : 1ère partie codée en Rust à la main pour travailler la logique algorithmique puis corrigée par Claude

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
trier paires par nombre décroissant, puis par id croissant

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

afficher top3[0].id × top3[1].id × top3[2].id
```
