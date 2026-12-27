// Story 119-5 (#1714) — la page où revenir après la connexion. Une redirection vers un autre site
// serait une faille : une ligne par forme connue, et une propriété sur toutes.

import { describe, expect, it } from 'vitest';
import { returnPath } from './return-path';

const ORIGINE = 'https://kesh.example';

const FORMES: [nom: string, recu: string | null, rendu: string][] = [
	['une page et sa recherche', '/reports?tab=journals&from=2026-01-01', '/reports?tab=journals&from=2026-01-01'],
	['un chemin encodé ordinaire', '/contacts?q=caf%C3%A9%20%26%20co', '/contacts?q=caf%C3%A9%20%26%20co'],
	['une adresse extérieure en simple paramètre', '/x?u=https://site.example', '/x?u=https://site.example'],
	['l’accueil', '/', '/'],
	['une page dont le nom commence par « login »', '/loginx', '/loginx'],
	['double barre', '//site.example', '/'],
	['double barre et chemin', '//site.example/x', '/'],
	['triple barre', '///site.example', '/'],
	['barre puis contre-oblique', '/\\site.example', '/'],
	['deux contre-obliques', '\\\\site.example', '/'],
	['adresse complète', 'https://site.example/x', '/'],
	['adresse complète de Kesh', 'https://kesh.example/x', '/'],
	['schéma sans barres', 'https:site.example', '/'],
	['javascript:', 'javascript:alert(1)', '/'],
	['data:', 'data:text/html,x', '/'],
	['double barre encodée', '%2F%2Fsite.example', '/'],
	['seconde barre encodée', '/%2Fsite.example', '/'],
	['contre-oblique encodée', '/%5Csite.example', '/'],
	['contre-oblique encodée plus loin', '/x%5C..%5Csite.example', '/'],
	['tabulation entre les barres', '/\t/site.example', '/'],
	['saut de ligne entre les barres', '/\n/site.example', '/'],
	['espace en tête', ' /reports', '/'],
	['chemin qui se résout en double barre (/.)', '/.//site.example', '/'],
	['chemin qui se résout en double barre (/x/..)', '/x/..//site.example', '/'],
	['point encodé qui se résout en double barre', '/%2e//site.example', '/'],
	['la connexion', '/login', '/'],
	['la connexion et sa recherche', '/login?next=/login', '/'],
	['sous la connexion', '/login/x', '/'],
	['la connexion encodée', '/%6Cogin', '/'],
	['la connexion par un détour', '/x/../login', '/'],
	['l’API', '/api/v1/companies/current', '/'],
	['l’API encodée', '/%61pi/v1/companies/current', '/'],
	['l’API seule', '/api', '/'],
	['l’API seule et une recherche', '/api?x=1', '/'],
	['l’API seule et une ancre', '/api#x', '/'],
	['l’état du serveur', '/health', '/'],
	['l’état du serveur et une recherche', '/health?x=1', '/'],
	['l’état du serveur et une ancre', '/health#x', '/'],
	['l’état du serveur encodé', '/%68ealth', '/'],
	['une page dont le nom commence par « api »', '/apis', '/apis'],
	['une page dont le nom commence par « health »', '/healthy', '/healthy'],
	['absent', null, '/'],
	['vide', '', '/'],
	['« % » seul', '%', '/'],
	['« % » mal formé dans le chemin', '/%', '/'],
	['port invalide', '//site.example:99999999', '/'],
];

describe('returnPath (#1714)', () => {
	it.each(FORMES)('%s : %j → %j', (_nom, recu, rendu) => {
		expect(returnPath(recu, ORIGINE)).toBe(rendu);
	});

	it.each(FORMES)('%s : le rendu reste sur l’origine de Kesh', (_nom, recu) => {
		const rendu = returnPath(recu, ORIGINE);
		expect(rendu.startsWith('/')).toBe(true);
		expect(new URL(rendu, ORIGINE).origin).toBe(ORIGINE);
	});
});
