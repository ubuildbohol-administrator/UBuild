type Ask = { heading: string; photos: string; logoFirst: boolean };

const app: Ask = { heading: 'Screenshots', photos: 'Show the main screens, starting with the one that explains it best.', logoFirst: true };
const device: Ask = { heading: 'Photos', photos: 'Start with a clear photo of the finished product. Then show the parts, the wiring and the device in use.', logoFirst: false };
const building: Ask = { heading: 'Renders and photos', photos: 'Start with the main render or a photo of the model. Then add plans, drawings and details.', logoFirst: false };

/** Which pictures suit a project. Only software usually has a logo; everything else leads with a photo. */
const ASKS: Record<string, Ask> = {
	'web-application': app,
	'mobile-application': app,
	'desktop-application': app,
	'game-development': app,
	'artificial-intelligence': app,
	hardware: device,
	iot: device,
	robotics: device,
	'embedded-system': device,
	'engineering-design': building,
	architecture: building,
	'fine-arts-and-design': { heading: 'Photos', photos: 'Start with a photo of the whole artwork. Then show details and how it was made.', logoFirst: false },
	research: { heading: 'Figures and photos', photos: 'Start with your poster or most important figure. Then add charts and photos of the testing.', logoFirst: false }
};

/** Categories that administrators add later get wording that fits anything. */
export const pictures = (category?: string): Ask => ASKS[category ?? ''] ?? { heading: 'Pictures', photos: 'Start with the picture that explains your project best.', logoFirst: true };
