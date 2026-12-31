// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

const base = '/boxscape';

// https://astro.build/config
export default defineConfig({
	site: 'https://gregbacchus.github.io',
	base,
	integrations: [
		starlight({
			title: 'boxscape',
			customCss: ['./src/styles/boxscape.css'],
			components: { Hero: './src/components/HomeHero.astro' },
			social: [{ icon: 'github', label: 'GitHub', href: 'https://github.com/gregbacchus/boxscape' }],
			sidebar: [
				{ label: 'Install', slug: 'install' },
				{
					label: 'File format',
					items: [
						{ label: 'Overview', slug: 'format' },
						{ label: 'Your first diagram', slug: 'format/first-diagram' },
						{ label: 'Canonical form', slug: 'format/canonical-form' },
						{ label: 'Layout and containers', slug: 'format/layout-and-containers' },
						{ label: 'Placing elements', slug: 'format/placing-elements' },
						{ label: 'Badges and text zones', slug: 'format/badges-and-text-zones' },
						{ label: 'Tables and entity diagrams', slug: 'format/tables-and-erds' },
						{ label: 'Callouts and legend', slug: 'format/callouts' },
						{ label: 'Icons', slug: 'format/icons' },
						{ label: 'Custom SVG', slug: 'format/svg' },
						{ label: 'Sequence diagrams', slug: 'format/sequence' },
						{ label: 'Styling and themes', slug: 'format/styling-and-themes' },
						{ label: 'Themes and palette', slug: 'format/themes-and-palette' },
						{ label: 'Connectors and anchors', slug: 'format/connectors-and-anchors' },
						{ label: 'Versioning', slug: 'format/versioning' },
					],
				},
				{
					label: 'Geometry resolution',
					items: [
						{ label: 'Resolving geometry', slug: 'format/resolving-geometry' },
						{ label: 'Text and measurement', slug: 'format/text-and-measurement' },
						{ label: 'Layout in depth', slug: 'format/layout-in-depth' },
						{ label: 'Anchors and spacing', slug: 'format/anchors-and-spacing' },
						{ label: 'Routes, jumps and labels', slug: 'format/routes-and-jumps' },
						{ label: 'Rounded corners', slug: 'format/rounded-corners' },
						{ label: 'Markers', slug: 'format/markers' },
						{ label: 'Geometry reference (generated)', slug: 'format/reference/geometry' },
					],
				},
				{
					label: 'Agent skills',
					items: [
						{ label: 'Overview', slug: 'skills' },
						{ label: 'Skills reference (generated)', slug: 'skills/reference' },
					],
				},
				{
					label: 'Format reference (generated)',
					items: [{ autogenerate: { directory: 'format/reference' } }],
				},
			],
		}),
	],
});
