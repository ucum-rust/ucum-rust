// Ask Cargo for the executable path once. This also handles custom target directories.
import { execFileSync } from 'node:child_process';

export function buildUcum(root) {
	const output = execFileSync(
		'cargo', ['build', '--quiet', '--bin', 'ucum', '--message-format=json-render-diagnostics'],
		{ cwd: root, encoding: 'utf8', maxBuffer: 16 * 1024 * 1024 }
	);
	for (const line of output.trim().split('\n')) {
		const message = JSON.parse(line);
		if (message.reason === 'compiler-artifact' && message.target.name === 'ucum' && message.executable) {
			return message.executable;
		}
	}
	throw new Error('Cargo did not report a ucum executable');
}
