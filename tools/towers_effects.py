import json,sys
sys.path.insert(0,'tools')
import towers_calc as c
E=["Darts pierce 1 more bloon.","Hits blimps for 1 extra damage.","Hurls spiked hairballs: +1 Damage. Can also pop Frozen bloons.","Hurls a juggernaut hairball: +2 Blimp Damage Bonus and +1 Pierce.",
"Throws faster: +1 Speed.","Throws even faster: +1 Speed.","Throws three darts per attack in a fixed spread.","Throws five darts per attack in a wider fixed spread.",
"Adds 0.5 Range.","Adds 0.5 Range. Can see camo.","Adds 0.5 Range and +1 Blimp Damage Bonus. Every tenth shot is a critical hit that deals extra damage.","Adds +2 Blimp Damage Bonus. Critical hits now come every fifth shot.",
"Throws faster: +1 Speed.","Attacks slow bloons by 25% for 0.5 s.","Swaps air blasts for a water whip: +2 Pierce. Pushes bloons slightly backward.","Wider water whips: +1 Pierce and +1 Blimp Damage Bonus. Strips Regrow from bloons hit.",
"Adds 1 Pierce.","Can see camo.","Hurls boulders: +1 Damage and +2 Blimp Damage Bonus. Boulders shatter into fragments.","Adds +2 Blimp Damage Bonus and +1 Pierce. Every fifth boulder stuns nearby bloons for a moment.",
"Adds 0.5 Range.","Adds 1 Pierce.","Shoots fireballs: +1 Speed. Bloons hit burn for a short time.","Fireballs become lightning: +2 Blimp Damage Bonus and +2 Pierce. Chains between bloons and stuns them briefly.",
"Shoots tacks faster: +1 Speed.","Shoots tacks even faster: +1 Speed.","Adds +1 Blimp Damage Bonus and +1 Pierce. Tacks catch fire.","Adds +1 Blimp Damage Bonus and +1 Pierce. Swaps tacks for a deadly ring of flame.",
"Adds 0.5 Range.","Adds 0.5 Range and +1 Pierce.","Adds 0.5 Range and +1 Pierce.","Adds +2 Blimp Damage Bonus. Spikes rain back down after flying out.",
"Adds 1 Pierce.","Adds 1 Pierce.","Shoots sixteen tacks per attack.","Shoots thirty-two tacks per attack.",
"Larger blasts: +0.5 Blast Radius and +1 Pierce.","Heavy bombs: +1 Blimp Damage Bonus and +1 Pierce.","Huge bombs: +1 Damage and +0.5 Blast Radius. Knocks bloons back along the track.","Adds +2 Blimp Damage Bonus, +1 Pierce, +0.5 Range and +0.5 Blast Radius. Explosions stun bloons for a short time.",
"Reloads faster: +1 Speed.","Swaps bombs for fish missiles: +1 Speed and +0.5 Range.","Adds +5 Blimp Damage Bonus.","Adds +5 Blimp Damage Bonus and +0.5 Range.",
"Adds 0.5 Range.","Explosions throw sharp fragments: +3 Pierce.","Throws out secondary bombs: +2 Pierce and +0.5 Blast Radius.","Cluster bombs send out more cluster bombs: +3 Pierce.",
"Adds 1 Damage. Shots can pop Frozen bloons.","Adds 2 Damage.","Adds 3 Damage and +4 Blimp Damage Bonus.","Adds 4 Damage and +16 Blimp Damage Bonus. Slows big blimps for a short time.",
"Adds 1 Damage. Can see camo.","Adds 1 Pierce. Damaged bloons spray sharp shrapnel.","Adds 1 Pierce. Shots bounce to new targets.","Adds 1 Damage and +1 Pierce.",
"Shoots faster: +1 Speed.","Shoots even faster: +1 Speed.","Shoots faster again: +1 Speed.","Fully automatic: +2 Speed.",
"Adds 0.5 Range.","Cats in range attack a little faster.","Adds 0.5 Range. Cats in range attack faster again.","Cats in range attack much faster.",
"Bloons in range can't regrow.","Cats in range can see camo.","Cats in range can pop Black and White bloons, whatever their damage type.","Ability: cats in range attack faster and pierce more for a short time.",
"Cats and upgrades of tier 3 or less bought in range cost a little less.","The discount on cats and upgrades of tier 3 or less in range grows.","Cats in range earn a little extra money per pop.","Adds 0.5 Range. Cats in range earn more money per pop, and a free Dart Cat appears every round.",
"Glue lasts 0.5 s longer and soaks through all layers.","Adds 1 Damage. Glued bloons pop a layer every few seconds.","Glues 1 extra bloon per squirt: +1 Pierce.","Adds 2 Damage. Acid also drops onto the track after a bloon pops.",
"Glues 1 extra bloon per squirt: +1 Pierce.","Glues 1 extra bloon per squirt: +1 Pierce.","Shoots glue faster: +1 Speed.","Shoots glue even faster: +1 Speed.",
"Glue lasts 0.5 s longer.","Glue slows bloons 25% more.","Glue lasts 0.5 s longer. Can glue Fish Blimps.","Glue lasts 0.5 s longer and slows 25% more. Popped glued bloons stun nearby bloons.",
"Freeze lasts 0.5 s longer. Bloons stay slow after thawing.","Can see camo.","Adds 1 Damage. Strips Camo and Regrow from bloons hit. Frozen bloons shatter when popped.","Adds 1 Damage and +2 Blimp Damage Bonus. Can freeze Fish Blimps. Frozen bloons take extra damage.",
"Freeze lasts 0.5 s longer.","Freezes more bloons: +2 Pierce.","Freezes more bloons: +2 Pierce and +0.5 Range. Slows bloons nearby.","Attacks faster: +1 Speed. Freeze lasts 0.5 s longer.",
"Adds 0.5 Range.","Freeze lasts 0.5 s longer. Can refreeze bloons right after they thaw.","Shoots small ice bombs: +1 Speed and +0.5 Range.","Attacks much faster over a longer range: +1 Speed, +4 Pierce and +0.5 Range.",
"Adds 1 Pierce.","Adds 1 Pierce. Shurikens home in on targets.","Throws two shurikens per attack in a tight spread.","Adds +2 Blimp Damage Bonus. Throws a burst of five shurikens, and every fourth attack calls a murder of crows.",
"Adds +1 Speed and 0.5 Range.","Adds 1 Pierce. Attacks strip Camo and Regrow from bloons hit.","Sends a crow decoy down the track that pushes bloons back and stalls them for 0.8 s.","Adds 1 Damage and +1 Blimp Damage Bonus. Bloons hit take 1 extra damage from every attack.",
"Adds 1 Pierce. Attacks can pop Frozen bloons.","Adds 0.5 Blast Radius. Every fourth attack throws an explosive tag.","Adds +2 Blimp Damage Bonus. Breathes fireballs that burn bloons over time.","Adds +8 Blimp Damage Bonus and +1 Pierce. Tags the strongest bloon, blimps first, which then explodes in black flames.",
"Shoots lasers instead of darts: +2 Pierce.","Adds +2 Blimp Damage Bonus and +1 Pierce.","Adds 1 Damage and +2 Blimp Damage Bonus.","Adds 1 Damage, +4 Blimp Damage Bonus and +2 Pierce.",
"Adds 1 Range.","Adds +2 Speed and 0.5 Range.","Shoots from two guns at once: +2 Speed.","A second gun shoots at another bloon: +2 Speed.",
"Adds 1 Pierce. Bloons are pushed backward after each hit.","Adds 0.5 Range. Can see camo.","Adds +2 Blimp Damage Bonus, +2 Pierce and 0.5 Range.","Adds +4 Blimp Damage Bonus, +3 Pierce and 0.5 Range. Darkshift ability reaches the whole map."]
assert len(E)==120
P=c.prices()
cost=[[P[(x[0],x[1],x[2])]] for x in c.U]
print(json.dumps({"kind":"applyEdits","base":0,"edits":[{"kind":"writeCells","sheet":"Upgrades","topLeft":"C2","rows":[[e] for e in E]},{"kind":"writeCells","sheet":"Upgrades","topLeft":"Q2","rows":cost}]}))
