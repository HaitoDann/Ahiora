# Spécification du protocole Ahiora

Unité: AHIO

## 1. Principe
Une monnaie qui permet de transférer et conserver de la valeur.
C'est chaine permissionnée qui peut ajouter ou retirer des validateurs
On exclu toute les mécanique de protocole comme le minage, le stake, les smart contract etc
L'émission est centralisé vers une réserve centrale.
(Je ne sais pas si je veux avoir une blockchain qui se souviens de toutes les transactions avec l'arrivée des nouveau protocole de cryptographie la blockchain risque de peser très lourd vite après le post quantum)

## 2. Primitives cryptographique


| Élément | Choix | Bibliothèque |
|---|---|---|
| Hachage | BLAKE3, 32 octets | `blake3` |
| Signature | ed25519 (RFC 8032) | `ed25519-dalek` |
| Adresse | 20 premiers octets de `H("ahi/address", clé publique)` | — |
| Affichage d'adresse | Bech32m, préfixe `ahi` (`ahi1…`), casse mixte refusée | `bech32` |

(Confirmer ces choix techniques et prendre en compte le post quantum et sa transition)


## 3. Unité et montant

1 AHIO possède 10⁹ unités soit 9 décimales. Tout montant est un `u64` en unités.
Le plafond maximal est de 10⁹ AHIO soit 1 milliard de token maximum et un total de 10¹⁸ unités.

## 4. Méthode d'emission Melt & Forge

Il faut voir Ahiora comme une forge avec une énorme cuve de métal. Pour forger une pièce il faut prendre du métal de la cuve et lorqu'il y a une transaction une fraction de pièce est refondu dans la cuve. Plus la cuve se vide moins la forge produit de pièce.
Melt + offre en circulation toujours égal à 1 Md.
La forge émet des token à chaque bloc (mettre en place un système d'epoch pour l'émission?)
Courbe à mieux définir avant lancement, l'émission être assez équilibré, assez lente pour que chaque personne même plus tard puisse aquérir de l'Ahio mais assez rapide pour pas que la majorité des token reste en sommeil trop longtemps, la forge sert à donner une limite pour éviter que la réserve distribue tout la première année
L'émission vers d'autre compte pour que l'AHIO se mette à circuler pourra se faire par plusieurs méthode hors du protocole et distribuer via transation partant de la réserve (à confirmer):
- Ahiora Quest (même principe que les Nerva quest, des petites missions faciles à prouver récompensé en AHIO)
- Ahiora Earn (inspiré de Qearn de Qubic, on immobilise ses AHIO pendant une durée et toute les semaine l'utilisateur récupère un petit rendement)
- Ahiora Funding (On pourrait concevoir une plateforme d'échange de service ou de ressource fonctionnant avec le AHIO et des gens qui proposent des projets interressant pourrait faire des demandes pour avoir un finacement en AHIO pour achter des services sur cette plateforme)
- Bug bounty (récompense en trouvant des bugs sur le protocole)
- Subvention pour les développeur qui aide à l'améliorations du protocole en codant ou trouvant de nouvelles idées
- Ahiora community (un mécanisme qui permettrait a la communauté Ahiora de voter pour des initiatives financé en ahiora)
Quelques idées comme ça, toujours en recherche

## 5. Comptes
Un compte possède une adresse, un solde et un nonce
(Je veux une solution pour empecher la création de millions de compte qui encombre la blockchain. Peut etre la possibilité de supprimer un compte)

## 6. Blocs

Bloc de 12 secondes



## 7. Consensus
Consensus PoA-BFT chaque validateur vote quand 2/3 sont d'accord on valide le bloc, on peut augmenter et réduire le nombre de validateur mais jamais en dessous de 3 ou 4. Pour moi 3 c'est plus adapté que 4, on garde une tolérance de panne de 1 validateur et c'est scalable et plus il y a de validateur plus la tolérance de panne est importante.

## 9 Genèse

