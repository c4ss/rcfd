// F-1546 (ADR 1625, addendum 3): the page of the small window that stands where there is nothing to show. It says what this
// program is and how Claude opens something. No link and no button: there is nothing to do in it but to read and close it.
import { words } from '../../shared/word-budget.js';
import './small.css';

export default function SmallPage({ project, reading }: { readonly project: string; readonly reading: boolean }) {
  // F-1689 (ADR 1773 D6)
  if (reading)
    return (
      <main className="sm">
        <h1>
          <span {...words('data')}>{project}</span>
        </h1>
        <p>rcfd is reading this project. The first time can take some minutes when it has many runs.</p>
        <p>Its windows come by themselves, and this one goes. Closing it ends the program.</p>
      </main>
    );
  return (
    <main className="sm">
      <h1>{project ? <span {...words('data')}>{project}</span> : 'rcfd Studio'}</h1>
      <p>rcfd computes flows and stresses of three-dimensional shapes. This program shows them, in windows that Claude opens while it works.</p>
      <p>{project ? 'No window of this project is open. Ask Claude to show you something, for example:' : 'Start Claude Code in the folder of a project and ask it to show you something, for example:'}</p>
      <blockquote>Show me the pressure on the wing.</blockquote>
      <p>{project ? 'The window comes by itself, and this one goes.' : 'The window comes by itself. This one can be closed.'}</p>
    </main>
  );
}
