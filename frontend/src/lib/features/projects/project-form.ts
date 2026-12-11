export type ChampProjet = 'code' | 'name' | 'description' | 'parent' | 'start' | 'end';
export interface ValeursProjet {
	code: string;
	name: string;
	description: string;
	parentId: number | null;
	startDate: string;
	endDate: string;
}
export function validateProjectForm(_v: ValeursProjet): { errors: Partial<Record<ChampProjet, string>> } {
	return { errors: {} };
}
export function classerRefusServeur(
	_erreur: unknown,
	_ctx: { parentChoisi: boolean },
): { champ: 'code' | 'parent' } | { formulaire: true } {
	return { formulaire: true };
}
