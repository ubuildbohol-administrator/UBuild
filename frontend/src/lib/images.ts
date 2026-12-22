export const MAX_IMAGES = 5;

/** A quick check before uploading. The API decides by the file's real content. */
export function imageProblem(file: { type: string; size: number }) {
	if (!['image/jpeg', 'image/png', 'image/webp'].includes(file.type)) return 'Use a JPEG, PNG or WebP image.';
	if (file.size > 5 * 1024 * 1024) return 'Images can be up to 5 MB each.';
	return null;
}
