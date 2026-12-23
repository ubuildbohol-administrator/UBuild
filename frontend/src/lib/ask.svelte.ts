import { beforeNavigate, goto } from '$app/navigation';

type Question = { title: string; text: string; confirm: string; cancel?: string; danger?: boolean };

/** What AskDialog in the root layout shows. The question stays while the pop-up fades out. */
export const asking = $state<{ open: boolean; question?: Question }>({ open: false });
let answer: ((yes: boolean) => void) | undefined;

/** Asks in UBuild's own pop-up instead of the browser's. Closing it any other way means no. */
export function ask(question: Question) {
	reply(false);
	asking.question = question;
	asking.open = true;
	return new Promise<boolean>((resolve) => (answer = resolve));
}
export function reply(yes: boolean) {
	asking.open = false;
	answer?.(yes);
	answer = undefined;
}

/** Call while a page with a form is being set up. */
export function askBeforeLeaving(unsaved: () => boolean) {
	let sure = false;
	beforeNavigate(async (navigation) => {
		if (sure || !unsaved()) return;
		navigation.cancel();
		// Closing the tab is the one case where only the browser may ask.
		const to = navigation.to?.url;
		if (navigation.willUnload || !to) return;
		sure = await ask({ title: 'Leave without saving?', text: 'Your latest changes will be lost.', confirm: 'Leave', cancel: 'Keep editing' });
		if (sure) await goto(to);
		sure = false;
	});
}
