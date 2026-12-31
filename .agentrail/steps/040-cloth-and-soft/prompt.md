Bending things, by constraints solved in colored batches (XPBD or a method argued better in docs/design.md).
Cloth from any mesh: stretch, shear, bend, pins, wind, collision with bodies and with itself, tearing. Soft bodies that keep their volume. Ropes and cables. Hair and fur: strands guided by simulated ones, grown over a surface with length, density, clump and curl by seed, traced as curves with a fiber material.
Two-way contact with step 39's rigid bodies.
Tests: a hanging cloth against a catenary, stiffness that does not depend on the step size, volume kept within a limit, no passing through a sphere at stated speeds, self-collision on a folded sheet, the same bake twice. 
Examples: a flag, a cloth over a table, a furry creature turning its head; time and memory recorded.