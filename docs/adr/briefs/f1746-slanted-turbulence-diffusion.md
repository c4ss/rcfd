# Brief F-1746: the slanted part of the diffusion in the turbulence equations

Registration: [ADR 1802](../1802-f1746-registration-the-diffusion-of-k-and-omega-on-slanted-cells.md).

**Goal.** One key, off by default and then bit for bit as today, that gives the equations of `k`, `omega`, `epsilon` and `nuTilda` the part of their diffusion that belongs to slanted cells, whatever their convection scheme is, without negative values. First for the steady solver with constant density.

**Wanted with it.** Limits before the code. Exact solutions on slanted cells with a known order; the channel on split bricks and on a free mesh at two sizes, at a fixed force; a plate with a friction law; a case with separation and a known answer; iterations and time. A planted fault that leaves the part out. A decision, by measurement, whether the missing part or the convection scheme moves the channel.

**Later stages.** Solvers in time, gas, `rsm`.
