type InstallPrompt = Event & { prompt(): Promise<{ outcome: 'accepted' | 'dismissed' }> };
declare global {
	interface Window {
		/** Chrome's offer to install, caught in app.html because it can come before the scripts. */
		installPrompt?: InstallPrompt;
	}
}

const LATER = 'install-later';

/** Whether UBuild can be put on this device's home screen, and the steps when the browser cannot do it itself. */
export const install = $state({ possible: false, offer: false, steps: false });

export const isApple = () => /iPhone|iPad/.test(navigator.userAgent) || (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);

/** Call once in the browser. */
export function watchInstall() {
	const installed = matchMedia('(display-mode: standalone)').matches || ('standalone' in navigator && navigator.standalone === true);
	install.possible = !installed && matchMedia('(pointer: coarse)').matches;
	addEventListener('appinstalled', () => Object.assign(install, { possible: false, offer: false, steps: false }));
}

/** Offers it once somebody has looked around, and only where it works. Not again after "Not now". */
export function maybeOffer() {
	if (install.possible && (window.installPrompt || isApple()) && !localStorage.getItem(LATER)) install.offer = true;
}

export function later() {
	install.offer = false;
	localStorage.setItem(LATER, 'yes');
}

export async function startInstall() {
	install.offer = false;
	const event = window.installPrompt;
	if (!event) return void (install.steps = true);
	window.installPrompt = undefined; // It works only once; Chrome sends a new one if the visitor says no.
	if ((await event.prompt()).outcome === 'dismissed') later();
}
