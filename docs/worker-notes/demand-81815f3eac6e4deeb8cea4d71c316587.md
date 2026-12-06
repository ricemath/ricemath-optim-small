I will add regression tests for the 22 listed mutations, keeping production code unchanged.
I will use repository fixtures and exact mathematical cases, and document equivalent mutations.
I will check the available mutation runner, run focused tests, and finish with tools/gate.sh.
The mutation runner is installed and found 762 mutations; I started it with two workers to obey the repository CPU limit.
Boundary cases include signed zero, one nonfinite Richardson sample, surplus matrix rows, and damping after rejected LM steps.
