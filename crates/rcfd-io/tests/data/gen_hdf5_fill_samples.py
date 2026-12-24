"""Write the HDF5 samples of F-1238 (ADR 1491 D2) with h5py and the HDF5 library of its package, by public functions only.

    python -m pip install --only-binary :all: h5py
    python gen_hdf5_fill_samples.py [output folder] (default: the folder of this script)

One file per format: `hdf5_fill_oldest.h5`, `hdf5_fill_newest.h5`. Every data set but `written` and the first chunk of `chunked` is
left without storage. Prints the versions, the storage of each data set and what the library itself reads.
"""

import ctypes
import glob
import os
import sys

import h5py
import numpy as np

UNSTORED = ["i32", "f64", "i64be", "str3", "scalar", "default", "undefined"]


def library():
    """The library of the package, for the one call that h5py does not offer: H5Pset_fill_value with no value."""
    (dll,) = glob.glob(os.path.join(os.path.dirname(h5py.__file__), "hdf5.dll"))
    lib = ctypes.CDLL(dll)
    lib.H5Pset_fill_value.argtypes = [ctypes.c_int64, ctypes.c_int64, ctypes.c_void_p]
    return lib


def write(path, libver):
    with h5py.File(path, "w", libver=libver) as f:
        f.create_dataset("i32", (5, 7), "<i4", fillvalue=-7)
        f.create_dataset("f64", (6,), "<f8", fillvalue=2.5)
        f.create_dataset("i64be", (10,), ">i8", fillvalue=-2)
        f.create_dataset("str3", (4,), "S3", fillvalue=b"abc")
        f.create_dataset("scalar", (), "<f8", fillvalue=0.125)
        f.create_dataset("default", (3, 4), "<u2")
        plist = h5py.h5p.create(h5py.h5p.DATASET_CREATE)
        plist.set_obj_track_times(False)
        kind = h5py.h5t.STD_U32LE
        if library().H5Pset_fill_value(plist.id, kind.id, None) < 0:
            sys.exit("H5Pset_fill_value failed")
        h5py.h5d.create(f.id, b"undefined", kind, h5py.h5s.create_simple((10,)), plist)
        f.create_dataset("written", data=np.array([1, 2, 3], "<i4"), fillvalue=9)
        f.create_dataset("chunked", (8,), "<i4", chunks=(4,), fillvalue=9)[:4] = [1, 2, 3, 4]
        f.create_dataset("large", (2**30 + 1,), "u1", fillvalue=5)


def show(path):
    print(os.path.basename(path), os.path.getsize(path), "bytes")
    with h5py.File(path, "r") as f:
        for name, d in f.items():
            offset, size = d.id.get_offset(), d.id.get_storage_size()
            if name in UNSTORED + ["large"] and (offset is not None or size != 0):
                sys.exit(f"{name} has storage: {offset}, {size}")
            defined = {0: "undefined", 1: "default", 2: "set"}.get(d.id.get_create_plist().fill_value_defined())
            try:
                got = "not read" if name == "large" else np.asarray(d[()]).reshape(-1).tolist()
            except Exception as e:  # noqa: BLE001 (whatever the library answers is the record)
                got = f"{type(e).__name__}: {e}"
            print(f"  {name}: {d.dtype} {d.shape}, offset {offset}, storage {size}, fill {defined}: {got}")


if __name__ == "__main__":
    folder = sys.argv[1] if len(sys.argv) > 1 else os.path.dirname(os.path.abspath(__file__))
    print("h5py", h5py.version.version, "HDF5", h5py.version.hdf5_version)
    for tag, libver in (("oldest", "earliest"), ("newest", "latest")):
        path = os.path.join(folder, f"hdf5_fill_{tag}.h5")
        write(path, libver)
        show(path)
