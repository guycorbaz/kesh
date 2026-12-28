/**
 * Story 34-3 (#967) — les contreparties d'une écriture manuelle ou d'un éclatement.
 *
 * Décision de Guy (fichier d'epic 34) : tout compte imputable est proposé, **sauf celui de la
 * banque** ; le filtre des classes 5, 6 et 7, recopié jusque-là dans les deux dialogues, est
 * retiré. Aucun rôle ne se déduit du numéro d'un compte (Story 14-3a) : le compte de la banque
 * est écarté par son **identifiant**, que le parent résout (`bank_account.journal_account_id`).
 *
 * La règle s'écrit ici une seule fois, pour `ManualMatchModal` et `TransactionSplitModal`
 * (AC-3, DRY). Le serveur reste juge : il refuse le compte de la banque en 400
 * `counterparty_equals_bank_ledger`, un compte archivé ou d'une autre société en 404, un
 * compte non imputable en 400 `ACCOUNT_NOT_POSTABLE` (`routes/reconciliation.rs`).
 */
import {
	isForeignCurrencyAccount,
	type AccountResponse,
	type AccountRole,
} from '$lib/features/accounts/accounts.types';

/**
 * Les comptes proposés comme contrepartie : actifs, imputables, de toute classe, sauf celui
 * de la banque.
 *
 * `bankLedgerAccountId` à `null` (chargement en cours, échec, compte bancaire absent ou non
 * relié) : aucun filtrage par identifiant — la garde serveur tranche (Story 15-6d, repli
 * inchangé). `active` et `postable` sont aussi filtrés par `AccountAutocomplete` ; ils le sont
 * ici pour que la fonction dise, seule, ce que le dialogue propose.
 */
export function counterpartyAccounts(
	accounts: readonly AccountResponse[],
	bankLedgerAccountId: number | null,
): AccountResponse[] {
	// Story 37-3b (AC-4) : ni compte en devise — le rapprochement passe en CHF
	// (37-3a refuse une contrepartie en devise).
	return accounts.filter(
		(a) => a.active && a.postable && a.id !== bankLedgerAccountId && !isForeignCurrencyAccount(a),
	);
}

/**
 * Story 35-7 (#1000, D1, C-e350-36) — la contrepartie choisie, si le dialogue la propose
 * toujours ; `null` sinon.
 *
 * Un compte peut sortir de la liste après avoir été choisi : le cas réel est celui du compte de
 * la banque, proposé tant que le parent n'a pas résolu `bankLedgerAccountId`, puis écarté quand
 * l'identifiant arrive. Le champ ne le trouvait plus et s'affichait vide, pendant que la valeur
 * gardait l'identifiant — un compte invisible partait au serveur, refusé en 400. Retiré de la
 * sélection, il laisse un champ vide **et** une valeur nulle : le message existant du dialogue
 * (« Compte de contrepartie obligatoire », « Ligne N : compte requis ») dit ce qui manque.
 *
 * Un identifiant **absent** de `accounts` (liste pas encore chargée, ou compte d'une autre
 * société) n'est pas jugé : il est gardé, et le serveur tranche, comme avant la story.
 */
export function keepOfferedCounterparty(
	id: number | null,
	accounts: readonly AccountResponse[],
	bankLedgerAccountId: number | null,
): number | null {
	if (id === null) return null;
	const account = accounts.find((a) => a.id === id);
	if (account === undefined) return id;
	return counterpartyAccounts([account], bankLedgerAccountId).length > 0 ? id : null;
}

/** Les deux rôles qui appellent l'avis débiteurs / créanciers (AC-4). */
export type ClaimRole = Extract<AccountRole, 'Receivable' | 'Payable'>;

/**
 * Story 34-3 (AC-4, C-e342-1) — le rôle de créance du compte choisi, s'il en porte un.
 *
 * Une écriture manuelle sur le compte débiteurs (ou créanciers) ne règle aucune facture : la
 * facture resterait due, sans lettrage, et rien ne le signalerait — le faux rattachement muet
 * du `CLAUDE.md`. Le dialogue avertit donc, sans bloquer. Seul le **rôle explicite** compte :
 * un compte 1100 sans rôle posé, ou un compte de TVA, n'avertit pas (hors périmètre écrit).
 */
export function claimRoleOf(account: AccountResponse | null | undefined): ClaimRole | null {
	const role = account?.role;
	return role === 'Receivable' || role === 'Payable' ? role : null;
}

/**
 * Le rôle de créance du compte `accountId`, lu dans la liste proposée ; `null` si aucun compte
 * n'est choisi ou s'il n'est pas dans la liste.
 */
export function claimRoleOfId(
	accounts: readonly AccountResponse[],
	accountId: number | null,
): ClaimRole | null {
	return accountId === null ? null : claimRoleOf(accounts.find((a) => a.id === accountId));
}

/**
 * Story 119-4 (#999) — le rôle dont l'avis s'affiche, ou `null` : celui du compte choisi, sauf
 * pour un **remboursement**, c'est-à-dire une sortie sur les débiteurs ou une entrée sur les
 * créanciers, que l'avis prenait pour un paiement. Le sens est celui de la **transaction**
 * (`transactionAmount`, signé), non d'une ligne d'éclatement. Montant nul ou illisible : le sens
 * n'est pas connu, l'avis reste. Seule règle d'affichage (revue de code P1 de la 34-3, B1-1) : le
 * composant d'avis et la rangée d'*Éclater* qui le porte la partagent.
 */
export function claimNoticeRole(
	accounts: readonly AccountResponse[],
	accountId: number | null,
	transactionAmount: string,
): ClaimRole | null {
	const role = claimRoleOfId(accounts, accountId);
	const montant = Number(transactionAmount);
	if (role === 'Receivable' && montant < 0) return null;
	if (role === 'Payable' && montant > 0) return null;
	return role;
}
