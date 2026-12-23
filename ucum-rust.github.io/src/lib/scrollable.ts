import type { Attachment } from 'svelte/attachments';

/**
 * Let the keyboard reach an element that scrolls sideways. It is a tab stop
 * only while its content overflows, so wide screens get no extra stops. Pass
 * a `label` when the element has no accessible name of its own.
 */
export function scrollable(label?: string): Attachment<HTMLElement> {
	return (element) => {
		const update = () => {
			const overflows = element.scrollWidth > element.clientWidth;
			if (overflows) element.tabIndex = 0;
			else element.removeAttribute('tabindex');
			if (label === undefined) return;
			if (overflows) {
				element.setAttribute('role', 'region');
				element.setAttribute('aria-label', label);
			} else {
				element.removeAttribute('role');
				element.removeAttribute('aria-label');
			}
		};
		// The content can change width while the element does not.
		const observer = new ResizeObserver(update);
		observer.observe(element);
		if (element.firstElementChild) observer.observe(element.firstElementChild);
		return () => observer.disconnect();
	};
}
