# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### terzaghi_bearing_capacity

**In plain words:** Gives the largest pressure that the ground under a foundation can take before it fails, by the classic Terzaghi method. Use it for a first check of a footing that is a long strip, a square or a circle.

### meyerhof_bearing_capacity

**In plain words:** Finds the largest pressure that the ground under a footing can carry, by the Meyerhof method. It allows for the shape of the footing, its depth and a slanted load. Use it when the load on a building column is not straight down.

### hansen_bearing_capacity

**In plain words:** Finds the largest pressure that the ground can carry under a footing, by the Hansen method. It also counts a sideways load, a tilted base and a sloping ground. Use it for a footing on a hillside or under a wall that is pushed sideways.

### general_bearing_capacity

**In plain words:** Adds up the three parts of the ground strength under a footing: the soil glue, the soil above the base and the soil weight. You give it the factors from any method. Use it when you have your own factor tables.

### groundwater_bearing_correction

**In plain words:** Gives the soil weights that you must use when water stands in the ground near a footing. Water lowers the weight that the ground can use. Use it when the water table is at the base of a footing or just under it.

### effective_footing

**In plain words:** Gives the width and the length of a footing that really carry the load when the load acts off the centre. Use it for a column that sits near the edge of its footing, or for a footing that also takes a bending push.

### gross_factor_of_safety

**In plain words:** Tells you how many times the ground strength is larger than the pressure that the footing puts on it. A result of one means failure. Use it to compare the ground strength with the full load of a building.

### net_factor_of_safety

**In plain words:** Tells you how many times the extra ground strength is larger than the extra pressure that the new building adds. It leaves out the weight of the soil that you dig out. Use it for a footing set deep in the ground.

### cyclic_stress_ratio

**In plain words:** Gives the size of the shaking load that an earthquake puts on a soil layer, as a share of the stress that the soil already carries. Use it to learn how hard a quake pushes sand that lies below the water table.

### magnitude_scaling_factor

**In plain words:** Gives a number that adjusts soil strength for the size of an earthquake. A small quake shakes for a short time, so the soil can take more. Use it when your quake is not of the standard size.

### liquefaction_safety

**In plain words:** Tells you how many times the strength of a sand layer is larger than the shaking of an earthquake. Below one, the sand can turn to liquid. Use it for loose wet sand, such as a river bank.

### pile_alpha_side

**In plain words:** Gives the load that the skin of a pile can carry in clay, from the clay strength along its sides. Use it for a driven or bored pile in soft or stiff clay where the pile hangs on the clay around it.

### pile_beta

**In plain words:** Gives the friction number between a pile and sand or silt. It comes from the sideways push of the soil and the roughness of the pile wall. Use it as the input of the side load of a pile in loose or dense sand.

### pile_beta_side

**In plain words:** Gives the load that the skin of a pile can carry in sand or silt, from the soil stress at the pile and the friction number. Use it for a pile in a layer of sand. Clay has its own function.

### pile_tip

**In plain words:** Gives the load that the bottom end of a pile can carry. It joins the clay strength and the weight of the soil above the tip. Use it for a pile that rests on a firm layer.

### pile_total_capacity

**In plain words:** Adds the side loads of all the layers along a pile to the load of its tip. You get the full load that the pile can take before it fails. Use it when a pile passes through more than one layer of soil.

### pile_allowable_load

**In plain words:** Gives the load that you may put on a pile in work. It is the failure load of the pile cut down by a safety number that you choose. Use it to set the load of a pile that a building will really carry.

### pile_alpha_transition

**In plain words:** Gives the clay adhesion number of a pile for a soil that lies between clay and sand. The number falls when the soil strength grows. Use it when a pile stands in a stiff soil that is not a clear clay.

### pile_block_capacity

**In plain words:** Gives the load that a group of piles can take if the piles and the soil between them act as one big block. Use it to check a close group of piles, where the block can fail as a whole before one pile does.

### pile_group_capacity

**In plain words:** Gives the load of a whole group of piles. It takes the smaller of two numbers: the single piles added with a loss for crowding, or the load of the soil block. Use it for a cap on many piles.

### point_load_stress

**In plain words:** Gives the added stress in the ground under a single point load, at a depth and a side distance that you choose. Use it for the push of a small heavy item, such as one tall mast or one post.

### line_load_stress

**In plain words:** Gives the added stress in the ground under a long thin load, such as a wall that stands on a narrow base. You choose the depth and the distance to the side of the line. Use it for a long wall or a rail.

### strip_load_stress

**In plain words:** Gives the added stress in the ground under a long load of a fixed width, such as a road bank or a wall footing. You choose the depth and the side position. Use it where the load is much longer than it is wide.

### circular_load_stress

**In plain words:** Gives the added stress in the ground straight under the middle of a round loaded area at a chosen depth. Use it for a round tank or a silo, when you need the stress on its axis.

### circular_load_stress_at

**In plain words:** Gives the added stress in the ground under a round loaded area at any side distance from its centre, not only on its axis. Use it for a round tank when you also want the stress near its edge or outside of it.

### rectangular_corner_stress

**In plain words:** Gives the added stress in the ground under one corner of a loaded rectangle at a chosen depth. Use it as a building block: you can join the corners of several rectangles for a point that is not at a corner.

### rectangular_load_stress

**In plain words:** Gives the added stress in the ground under any point of a loaded rectangle, inside or outside it. It joins four corner rectangles for you. Use it for a floor slab or a footing when you want the stress under its middle.

### primary_consolidation_settlement

**In plain words:** Gives how far a clay layer sinks, in the end, when the load on it grows and the water slowly leaves it. It treats old pressure and new pressure with different stiffness. Use it for a building on soft clay.

### consolidation_time_factor

**In plain words:** Gives a time number for a clay layer that squeezes out its water. It joins the time that has passed, the speed of the water flow and the longest path that the water must take. Use it to ask how far a settlement has come.

### degree_of_consolidation

**In plain words:** Tells you what share of the final settlement of a clay layer has taken place at a given time number. Zero means no settlement, one means all of it. Use it to follow how fast a building on clay sinks.

### time_factor_from_degree

**In plain words:** Gives the time number that a clay layer needs to reach a share of its final settlement. It is the reverse of the average settlement share. Use it to plan how long to wait before you build.

### degree_of_consolidation_at_depth

**In plain words:** Tells you what share of the extra water pressure has gone out of the clay at one level in the layer. Use it when you need the state at a chosen depth, for instance in the middle of a thick clay layer.

### degree_of_consolidation_hand

**In plain words:** Gives the share of the final settlement from a short hand method with two simple curves, instead of a long sum. Use it for a quick check on paper, when you do not need the full precision of the series form.

### immediate_elastic_settlement

**In plain words:** Gives how far the ground sinks at once when a load is put on it, before any water leaves it. It uses the stiffness of the soil and a shape number. Use it for a footing on sand or on firm soil.

### corner_influence_factor

**In plain words:** Gives a shape number for the settlement under the corner of a loaded rectangle. It depends only on how much longer the rectangle is than it is wide. Use it in the immediate settlement of a footing.

### centre_influence_factor

**In plain words:** Gives a shape number for the settlement under the middle of a loaded rectangle. It is twice the corner number of the same shape. Use it when the point of interest is at the centre of a footing or a slab.

### secondary_compression_settlement

**In plain words:** Gives how far a clay layer goes on sinking slowly after most of its water has left. It grows with the log of time. Use it for a building on soft or organic clay when you ask about the years after construction.

### infinite_slope_safety

**In plain words:** Tells you how many times the soil strength on a long straight slope is larger than the pull that makes it slide. Use it for a thin layer of soil on a long hillside, such as a road cut or an old landfill cover.

### infinite_slope_safety_water

**In plain words:** Tells you the same safety number for a long straight slope, but with water in the soil above the sliding surface. Water makes the slope less safe. Use it for a hillside after heavy rain.

### fellenius_slices

**In plain words:** Tells you how safe a sliding mass of soil is, by cutting it into thin vertical slices and adding up their pull and their hold. It is the simple, quick method. Use it for a first check of an embankment or a dam slope.

### bishop_simplified_slices

**In plain words:** Tells you how safe a sliding mass of soil is, by cutting it into slices and repeating until the answer is steady. It is more exact than the quick slice method. Use it for a dam or a cut.

### circle_slices

**In plain words:** Cuts a round sliding mass of soil into thin vertical slices for you. You give the slope, the circle and the soil, and you get each slice with its weight, width, tilt and water pressure. Use it to feed a slice method.

### void_ratio_from_porosity_batch

**In plain words:** Does the same work as the plain function, for a whole list of soil samples in one call. It gives the share of empty space compared with solid grains for each sample. Use it when you have many lab results at once.

### unit_weight_dry_batch

**In plain words:** Does the same work as the plain function, for a whole list of soil samples in one call. It gives the weight of a cubic metre of dry soil for each sample. Use it when you have many borehole records.

### unit_weight_saturated_batch

**In plain words:** Does the same work as the plain function, for a whole list of soil samples in one call. It gives the weight of a cubic metre of soil with all its empty space full of water. Use it for a long table of layers.

### darcy_velocity_batch

**In plain words:** Does the same work as the plain function, for a whole list of cases in one call. It gives how fast water moves through the soil for each pair of soil leak rate and water slope. Use it for a long series of tests.

### critical_hydraulic_gradient_batch

**In plain words:** Does the same work as the plain function, for a whole list of soil samples in one call. It gives the water slope at which upward flow lifts the grains for each sample. Use it to check many places under a dam.

### effective_vertical_stress_batch

**In plain words:** Does the same work as the plain function, for a whole list of depths in one call. It gives the stress that the grains carry for each total stress and water pressure. Use it for a long profile of a borehole.

### mohr_coulomb_shear_strength_batch

**In plain words:** Does the same work as the plain function, for a whole list of cases in one call. It gives the sliding strength of the soil for each cohesion, grain stress and friction angle. Use it for many layers or many test results.
