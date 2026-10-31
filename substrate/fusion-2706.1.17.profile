design	step	word	shape	B-rep (V,E,F,L,S,G)	STEP (V,E,F,L,S,G)	seam term (B-rep - STEP)	receipt
plate	pad	pad	rectangle	(8,12,6,6,1,0)	(8,12,6,6,1,0)	(0,0,0,0,0,0)	cad-core-034-R3
plate	hole	pocket through	circle	(10,14,7,10,1,1)	(10,15,7,9,1,1)	(0,-1,0,+1,0,0)	cad-core-034-R3
blind-circle	pad	pad	rectangle	(8,12,6,6,1,0)	(8,12,6,6,1,0)	(0,0,0,0,0,0)	cad-core-034-R4
blind-circle	hole	pocket to depth	circle	(10,14,8,10,1,0)	(10,15,8,9,1,0)	(0,-1,0,+1,0,0)	cad-core-034-R4
spindle-housing	pad	pad	rectangle	(8,12,6,6,1,0)	(8,12,6,6,1,0)	(0,0,0,0,0,0)	cad-core-034-R4
spindle-housing	bore	pocket through	circle	(10,14,7,10,1,1)	(10,15,7,9,1,1)	(0,-1,0,+1,0,0)	cad-core-034-R4
spindle-housing	hole1	pocket through	circle	(12,16,8,14,1,2)	(12,18,8,12,1,2)	(0,-2,0,+2,0,0)	cad-core-034-R4
spindle-housing	hole2	pocket through	circle	(14,18,9,18,1,3)	(14,21,9,15,1,3)	(0,-3,0,+3,0,0)	cad-core-034-R4
spindle-housing	hole3	pocket through	circle	(16,20,10,22,1,4)	(16,24,10,18,1,4)	(0,-4,0,+4,0,0)	cad-core-034-R4
spindle-housing	hole4	pocket through	circle	(18,22,11,26,1,5)	(18,27,11,21,1,5)	(0,-5,0,+5,0,0)	cad-core-034-R4
# note: sketch.<object>.solve reads 0 where Fusion accepted every constraint the script added (it gives no solver code and raises on one it refuses). It says less than a solver's return, and is not improved (T5 rulings on cad-core-034-R6, ruling 2).
# note: feature.<object>.valid is isSolid and every shell closed; dof is not printed, Fusion gives no number.
