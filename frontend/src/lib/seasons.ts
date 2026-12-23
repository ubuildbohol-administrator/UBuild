/** The looks an administrator can choose for the whole site. Their colours are in seasons.css. */
export const SEASONS = {
	none: { label: 'UBuild', text: 'The usual blue and gold', bar: ['#f1f3f8', '#0c111d'] },
	christmas: { label: 'Christmas', text: 'Santa hats and falling snow', bar: ['#eff5f1', '#0b1713'] },
	new_year: { label: 'New Year', text: 'Party hats and gold confetti', bar: ['#f2f3fa', '#090c1a'] },
	valentines: { label: "Valentine's", text: 'Heart headbands and drifting hearts', bar: ['#fbf1f4', '#1a0d13'] },
	graduation: { label: 'Graduation', text: 'Graduation caps and confetti', bar: ['#f5f3ec', '#10121c'] },
	fiesta: { label: 'Fiesta', text: 'Salakot hats and bright paper', bar: ['#fdf4e6', '#171009'] },
	halloween: { label: 'Halloween', text: 'Witch hats and small bats', bar: ['#f6f1ea', '#120d18'] },
} as const satisfies Record<string, { label: string; text: string; /** The page's background, light and dark, for the bar around a phone's clock. */ bar: readonly [string, string] }>;
export type Season = keyof typeof SEASONS;
export const isSeason = (value: unknown): value is Season => typeof value === 'string' && Object.hasOwn(SEASONS, value);
