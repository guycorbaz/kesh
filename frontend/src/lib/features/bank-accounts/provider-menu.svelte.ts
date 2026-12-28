/**
 * Les pages de prestataires que le menu offre (Svelte 5 runes) — Story 120-5a (#1888).
 *
 * *PayPal*, *Wise* et *Stripe* ne paraissent que si la société a un compte de ce prestataire non
 * archivé, **clos compris**. Lu par le layout `(app)` (`load`), tenu à jour par la page des comptes
 * bancaires après chaque relecture (`set`) et vidé au changement d'utilisateur (`clear`).
 *
 * | État | Entrées |
 * |---|---|
 * | lecture en cours | aucune |
 * | lue | celles dont un compte porte le prestataire |
 * | échec | les trois |
 *
 * Sur le modèle de `company-identity.svelte.ts` : une lecture tardive ne l'emporte jamais sur un
 * `set()` ou un `clear()` survenu pendant son vol (numéro de séquence).
 */
import { listBankAccounts, type BankAccountSummary } from './bank-accounts.api';
import { isPaypal, isStripe, isWise, type ConfigurableProvider, type ProviderSource } from './provider';

const REGLES: Record<ConfigurableProvider, (a: ProviderSource) => boolean> = {
	paypal: isPaypal,
	wise: isWise,
	stripe: isStripe,
};

type Lecture =
	| { etat: 'en-cours' }
	| { etat: 'lue'; comptes: readonly BankAccountSummary[] }
	| { etat: 'echec' };

let _lecture = $state.raw<Lecture>({ etat: 'en-cours' });
// ⚠️ Un `let` ordinaire, volontairement pas un `$state` (voir `company-identity.svelte.ts`).
let seq = 0;

export const providerMenu = {
	/** L'entrée du prestataire paraît-elle ? */
	shows(provider: ConfigurableProvider): boolean {
		if (_lecture.etat === 'echec') return true;
		return _lecture.etat === 'lue' && _lecture.comptes.some(REGLES[provider]);
	},

	/** Lit les comptes, sans les archivés, avec les clos. Ne propage jamais d'erreur. */
	async load(): Promise<void> {
		const mine = ++seq;
		_lecture = { etat: 'en-cours' };
		try {
			const comptes = await listBankAccounts(false, true);
			if (mine !== seq) return;
			_lecture = { etat: 'lue', comptes };
		} catch (err) {
			if (mine !== seq) return;
			_lecture = { etat: 'echec' };
			console.error('provider menu: lecture des comptes bancaires impossible', err);
		}
	},

	/** Adopte une liste relue ailleurs ; les archivés y sont écartés. */
	set(comptes: readonly BankAccountSummary[]): void {
		seq++;
		_lecture = { etat: 'lue', comptes: comptes.filter((a) => !a.archived) };
	},

	/** Oublie tout. Une lecture en vol devient sans effet. */
	clear(): void {
		seq++;
		_lecture = { etat: 'en-cours' };
	},
};
