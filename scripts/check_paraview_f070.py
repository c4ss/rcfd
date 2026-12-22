"""F-070 (ADR 1336): opens the files of `vtk_set_f070` in ParaView and compares them with expected.json. Manual, not part of CI.

    cargo run --release -p rcfd-api --example vtk_set_f070 -- <folder>
    pvpython --force-offscreen-rendering check_paraview_f070.py <folder>

Each line starts with PASS, FAIL or INFO. The exit status is 1 if any line is FAIL.
"""
import json
import os
import sys

import numpy as np
from paraview import servermanager
from paraview import simple as pv
from paraview.vtk.util.numpy_support import vtk_to_numpy
from paraview.modules.vtkRemotingCore import vtkProcessModule  # noqa: F401  (fails outside ParaView)

SIZE_LIMIT = 1e-9
fails = 0


def say(text):
    """Straight to the standard output: pvpython sends `print` to the VTK output window, which `main` replaces."""
    os.write(1, (text + "\n").encode())


def report(ok, text):
    global fails
    fails += not ok
    say(("PASS " if ok else "FAIL ") + text)


def leaf(data):
    """The one data set of `data`, through composite levels."""
    while data.IsA("vtkCompositeDataSet"):
        it = data.NewIterator()
        it.InitTraversal()
        leaves = []
        while not it.IsDoneWithTraversal():
            leaves.append(it.GetCurrentDataObject())
            it.GoToNextItem()
        if len(leaves) != 1:
            raise ValueError(f"{len(leaves)} data sets")
        data = leaves[0]
    return data


def compare(name, source, want):
    data = leaf(servermanager.Fetch(source))
    cells, points = np.array(want["sizes"]), np.array(want["points"])
    got = vtk_to_numpy(data.GetPoints().GetData())
    report(data.GetNumberOfCells() == want["cells"] and np.array_equal(got, points),
           f"{name}: N {data.GetNumberOfCells()} cells, {len(got)} points, coordinates equal")
    lo, hi = points.min(axis=0), points.max(axis=0)
    report(tuple(data.GetBounds()) == tuple(np.column_stack([lo, hi]).ravel()), f"{name}: N bounds {data.GetBounds()}")
    held = {data.GetCellData().GetArrayName(i) for i in range(data.GetCellData().GetNumberOfArrays())}
    for array, values in want["arrays"].items():
        if array not in held:
            report(False, f"{name}: V array {array} is missing")
            continue
        a, w = vtk_to_numpy(data.GetCellData().GetArray(array)), np.array(values)
        same = a.dtype == np.float64 and a.shape == w.shape and a.tobytes() == w.tobytes()
        report(same, f"{name}: V {array}, {w.size} values, equal bit for bit")
    more = held - set(want["arrays"])
    if more:
        say(f"INFO {name}: arrays not compared: {sorted(more)}")
    flat = data.IsA("vtkPolyData")
    size = pv.CellSize(Input=source)
    size.UpdatePipeline()
    g = vtk_to_numpy(leaf(servermanager.Fetch(size)).GetCellData().GetArray("Area" if flat else "Volume"))
    worst = float(np.abs(g / cells - 1).max()) if g.shape == cells.shape else float("inf")
    report(worst <= SIZE_LIMIT, f"{name}: G worst relative {'area' if flat else 'volume'} difference {worst:.2e} (limit {SIZE_LIMIT})")
    pv.Delete(size)


def picture(name, source, array, folder):
    view = pv.CreateRenderView()
    view.ViewSize = [640, 400]
    view.OrientationAxesVisibility = 0
    view.UseColorPaletteForBackground = 0
    view.BackgroundColorMode = "Single Color"
    view.Background = [1, 1, 1]
    shown = pv.Show(source, view)
    pv.ColorBy(shown, ("CELLS", array))
    shown.RescaleTransferFunctionToDataRange(True)
    if name != "flow.vtu" and not name.startswith(("flow", "series")):
        view.CameraPosition = [4, 3, 5]
    view.ResetCamera()
    pv.Render(view)
    path = os.path.join(folder, name + ".png")
    pv.SaveScreenshot(path, view)
    reader = pv.OpenDataFile(path)
    reader.UpdatePipeline()
    image = leaf(servermanager.Fetch(reader))
    px = vtk_to_numpy(image.GetPointData().GetScalars())[:, :3]
    drawn = px[(px != 255).any(axis=1)]
    share, colours = len(drawn) / len(px), len(np.unique(drawn, axis=0))
    report(share >= 0.02 and colours >= 3, f"{name}: P {100 * share:.1f} % of the picture drawn, {colours} colours")
    pv.Delete(reader)
    pv.Delete(view)


def main(folder):
    say(f"INFO {pv.GetParaViewSourceVersion()}")
    log = servermanager.vtk.vtkStringOutputWindow() if hasattr(servermanager, "vtk") else None
    if log is None:
        from paraview.modules.vtkCommonCore import vtkStringOutputWindow
        log = vtkStringOutputWindow()
    log.SetInstance(log)
    expected = json.load(open(os.path.join(folder, "expected.json")))
    for name, want in expected.items():
        try:
            before = len(log.GetOutput())
            source = pv.OpenDataFile(os.path.join(folder, name))
            if source is None:
                report(False, f"{name}: O no reader")
                continue
            source.UpdatePipeline()
            said = log.GetOutput()[before:].strip()
            report(not said, f"{name}: O opened by {source.GetXMLName()}" + (f"; {said}" if said else ""))
            if "steps" in want:
                times = list(source.TimestepValues)
                report(times == [s["time"] for s in want["steps"]], f"{name}: T time steps {times}")
                for step in want["steps"]:
                    source.UpdatePipeline(step["time"])
                    pv.GetAnimationScene().AnimationTime = step["time"]
                    compare(f"{name} at {step['time']}", source, step["data"])
                array = "p"
            elif "pieces" in want:
                parts = [expected[p] for p in want["pieces"]]
                joined = {
                    "cells": sum(p["cells"] for p in parts),
                    "points": sum((p["points"] for p in parts), []),
                    "sizes": sum((p["sizes"] for p in parts), []),
                    "arrays": {a: sum((p["arrays"][a] for p in parts), []) for a in parts[0]["arrays"]},
                }
                compare(name, source, joined)
                array = "s"
            else:
                compare(name, source, want)
                array = next(a for a in ("p", "s", "wall_y_plus") if a in want["arrays"])
            picture(name, source, array, folder)
            pv.Delete(source)
        except Exception as e:  # a file that cannot be read is a finding, and the others are still read
            report(False, f"{name}: {type(e).__name__}: {e}")
    say(f"INFO {fails} failed")
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
