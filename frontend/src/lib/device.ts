/** "Chrome on Windows" from a browser's user agent. Order matters: Edge and Opera also say Chrome, and Chrome also says Safari. */
const BROWSERS = [['Edg', 'Edge'], ['OPR/', 'Opera'], ['SamsungBrowser', 'Samsung Internet'], ['Firefox', 'Firefox'], ['FxiOS', 'Firefox'], ['CriOS', 'Chrome'], ['Chrome/', 'Chrome'], ['Safari/', 'Safari']] as const;
const SYSTEMS = [['iPhone', 'iPhone'], ['iPad', 'iPad'], ['Android', 'Android'], ['Windows', 'Windows'], ['CrOS', 'ChromeOS'], ['Mac OS X', 'Mac'], ['Linux', 'Linux']] as const;

export function device(agent: string | null | undefined) {
	const find = (list: readonly (readonly [string, string])[]) => list.find(([mark]) => agent?.includes(mark))?.[1];
	const browser = find(BROWSERS);
	const system = find(SYSTEMS);
	return {
		name: browser && system ? `${browser} on ${system}` : (browser ?? system ?? 'Unknown device'),
		phone: /iPhone|Android.*Mobile/.test(agent ?? '')
	};
}
