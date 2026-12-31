# Guide: numbers with an uncertainty

No library signatures changed. The guide uses the existing plain and measured-input
effective-stress calls in each current language package.

The generator derives the nominal result and standard deviation from the existing
soil oracle row and its gradient. The runners compare the displayed output at its
printed precision; they do not establish a new numerical-accuracy bound.

The guide covers independence, correlations, first-order propagation, warnings,
unavailable outputs and exact or measured settings. It leaves distribution fitting,
Monte Carlo sampling and site-specific uncertainty estimation to the caller.
