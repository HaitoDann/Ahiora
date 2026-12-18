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
| Clé publique typée | 1 octet d'algorithme ‖ clé (`0x01` = ed25519) | — |

Un nouvel algorithme (post-quantique) s'ajoute par une nouvelle version du protocole, sans
changer les adresses existantes.



## 3. Unité et montant

1 AHIO possède 10⁹ unités soit 9 décimales. Tout montant est un `u64` en unités.
Le plafond maximal est de 10⁹ AHIO soit 1 milliard de token maximum et un total de 10¹⁸ unités.

## 4. Méthode d'emission Melt & Forge

Il faut voir Ahiora comme une forge avec une énorme cuve de métal. Pour forger une pièce il faut prendre du métal de la cuve et lorqu'il y a une transaction une fraction de pièce est refondu dans la cuve. Plus la cuve se vide moins la forge produit de pièce.
Réservoir + offre en circulation = 1 Md.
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
Un compte a un solde nul ou au moins égal au solde minimum (0,01 AHIO).
Un compte n'est jamais supprimé : son nonce empêche le rejeu.

## 6. Transactions

Deux types de transaction : `Transfer` et `SetValidators`.

### 6.1 Transfert

Champs : `chain_id`, `from` (clé publique), `to` (adresse), `amount`, `fee`,
`nonce`, `signature`.

La signature porte sur `H("ahi/tx", encodage de tous les champs sauf la
signature)`.

Un transfert est valide si et seulement si :

1. `chain_id` est celui de la chaîne ;
2. la signature est valide pour `from` ;
3. `nonce` est égal au nonce du compte émetteur ;
4. `fee ≥ frais_minimum` (paramètre de genèse, proposé : 0,001 AHIO) ;
5. `amount > 0` ;
6. `solde(from) ≥ amount + fee` ;
7. après le transfert, chaque compte touché a un solde nul ou au moins
   égal au solde minimum (0,01 AHIO).

Effet : `solde(from) −= amount + fee`, `solde(to) += amount`,
`nonce(from) += 1`. Les frais sont fondus : l'offre baisse de `fee`,
le réservoir monte de `fee`.

### 6.2 Limites

- Au plus 2 000 transactions par bloc.

### 6.3 Changement de validateurs

Champs : `chain_id`, `validators` (liste des clés typées), `nonce`,
`signature` de la clé d'administration.

Valide si et seulement si :

1. la signature est celle de la clé d'administration (fixée en genèse) ;
2. `nonce` est égal au nonce de l'administration ;
3. la liste contient au moins 4 validateurs, sans doublon.

Effet : le nouvel ensemble entre en vigueur 7 200 blocs (≈ 1 jour) après
le bloc qui contient la transaction. Une nouvelle transaction de ce type
remplace un changement en attente.

## 7. Blocs

Un bloc vise 12 secondes. En-tête : `chain_id`, `height`, `prev_hash`,
`timestamp_ms` (indicatif, hors économie), `proposer`, `tx_root`,
`state_root`.

Application : les transactions dans l'ordre, puis la forge. Une seule
transaction invalide rend le bloc entier invalide.


## 8. Consensus

BFT de type Tendermint (algorithme publié). Avec n validateurs à poids
égal, le quorum est strictement plus des 2/3 de n ; on tolère
f = (n − 1) / 3 pannes (arrondi vers le bas). Minimum : 4 validateurs.
Un validateur ne signe jamais deux votes différents pour la même hauteur,
le même tour et le même type.

## 9. Genèse

BFT de type Tendermint (algorithme publié). Avec n validateurs à poids
égal, le quorum est strictement plus des 2/3 de n ; on tolère
f = (n − 1) / 3 pannes (arrondi vers le bas). Minimum : 4 validateurs.
Un validateur ne signe jamais deux votes différents pour la même hauteur,
le même tour et le même type.
