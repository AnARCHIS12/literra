# Spécification Littéra

## Version

Spécification initiale de conception : 0.1.

Cette version décrit l'architecture cible. Les éléments marqués comme futurs ne sont pas encore des fonctionnalités garanties par le compilateur actuel.

## Grammaire

La grammaire normative sera publiée sous forme EBNF dans `spec/grammar.ebnf`.

La prose littéraire n'est pas analysée par un modèle d'IA et ne dépend d'aucun service distant. Les phrases valides sont reconnues par le parser.

## Compatibilité

Une version majeure peut modifier la grammaire ou la sémantique.

Une version mineure ajoute des constructions compatibles.

Les programmes peuvent déclarer une version :

    langage Littéra 1

## Principes de conception

1. Déterminisme.
2. Compilation reproductible.
3. Portabilité.
4. Sécurité par défaut.
5. Interopérabilité.
6. Lisibilité humaine.
7. Aucun service distant obligatoire.
8. Aucun runtime propriétaire obligatoire.
9. Les performances doivent rester mesurables.
10. Le langage doit rester utilisable par des développeurs expérimentés.

## Ce que Littéra n'est pas

Littéra n'est pas :
- un chatbot qui transforme une demande en code ;
- un générateur de pseudocode ;
- une interface no-code ;
- une surcouche de Rust ;
- un simple moteur de templates.

Le texte source possède une sémantique propre et stable.

## Évolution

Le compilateur actuel constitue le jalon 0.1 du frontend expérimental.

La prochaine étape de développement consiste à séparer le prototype initial en crates et à introduire l'AST et l'IR normatifs.
