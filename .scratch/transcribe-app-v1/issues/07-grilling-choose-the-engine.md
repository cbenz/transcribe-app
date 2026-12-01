# Choose the time-stretch engine

Type: grilling
Status: claimed
Blocked by: 06

## Question

Which engine does v1 ship, and what does that commit us to?

Read the bench report together: the author's blind A/B verdict decides, the objective
measurements only rank. Then settle the consequences:

- The lowest stretch factor v1 claims to support, and what the UI does below it.
- Pitch shift: a separate engine or the chosen one's own pitch stage? Formant handling?
- The licence consequence and how it constrains distribution, recorded as an ADR.
- The fallback if the chosen engine is abandoned upstream.
