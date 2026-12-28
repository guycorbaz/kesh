// See https://svelte.dev/docs/kit/types#app.d.ts
// for information about these interfaces
declare global {
	namespace App {
		// interface Error {}
		// interface Locals {}
		// interface PageData {}
		interface PageState {
			/** La page ouverte place le curseur sur son titre (`invoices/[id]`, après un enregistrement). */
			focusTitle?: boolean;
		}
		// interface Platform {}
	}
}

export {};
