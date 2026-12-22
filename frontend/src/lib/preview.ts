import type { Meta, Preview } from '#lib/types.ts';

/** Shapes an unpublished version like a public project, for the shared project page. */
export function fromPreview({ editor, description_html }: Preview, meta: Meta) {
	const v = editor.version;
	const accepted = editor.members.filter((m) => m.status === 'accepted');
	const department = meta.departments.find((d) => d.id === v.primary_department_id) ?? editor.owner.department;
	const others = new Map(accepted.map((m) => [m.person.department.id, m.person.department]));
	others.delete(department.id);
	return {
		title: v.title,
		logo: v.logo,
		short_description: v.short_description,
		description_html,
		department,
		additional_departments: [...others.values()],
		category: meta.categories.find((c) => c.id === v.category_id) ?? null,
		dev_status: v.dev_status ?? '',
		project_type: v.project_type,
		links: v,
		tags: v.tags,
		images: v.images,
		team: accepted,
		started_on: v.started_on,
		completed_on: v.completed_on,
		academic_year: v.academic_year
	};
}
