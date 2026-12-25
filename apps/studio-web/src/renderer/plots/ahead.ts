// F-1364 (ADR 1447; G21): the shaders of the plots' lines, made once while the page is idle, before any plot is opened.
//
// Every plot has a renderer of its own, which makes its shaders again. The second time costs about half: the graphics
// process keeps the programs it has linked, and the page's code that builds them has been compiled. So one small plot
// with a solid and a dashed line is drawn here, on a canvas that is never added to the document, and thrown away. It
// goes the way every plot goes (`LinePlot`), so it holds the window for no longer than its pieces.
import { LinePlot } from './linePlot.js';
import { SeriesData } from './series.js';
import { MONITOR_STYLE, residualStyles } from './style.js';

/** Draws the plot that is thrown away. Never rejects: without it the first plot makes its shaders itself. */
export async function makePlotShadersAhead(): Promise<void> {
  const plot = new LinePlot(document.createElement('canvas'), false);
  try {
    await plot.init();
    plot.resize(32, 32, window.devicePixelRatio || 1);
    const styles = [MONITOR_STYLE, residualStyles(['res_u']).get('res_u')!];
    plot.sync(
      new Map(
        styles.map((style, i) => {
          const data = new SeriesData(String(i), '', 2);
          data.replace('', Float64Array.of(0, 1), Float64Array.of(i, 1 - i));
          return [String(i), { data, style }] as const;
        }),
      ),
    );
    plot.setRange({ xlo: 0, xhi: 1, ylo: 0, yhi: 1 });
    await plot.drawn();
  } catch {
    // no GPU here, or it was lost: the first plot says so itself
  } finally {
    plot.dispose();
  }
}
