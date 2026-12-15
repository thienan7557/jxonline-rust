function main()
	if (GetFaction() == "峨嵋派") then
		LearnSkills()
		Say("穆云慈：四象同归是本派的精妙武艺，修为够了贫尼便传授于你，好生修行吧。", 0)
	else
		Say("穆云慈：施主与我佛有缘，不知找贫尼有何事？", 0)
	end
end;

function LearnSkills()
	local nLevel = GetLevel()
	local tbSkill = {
		{82, 20, "四象同归"},
	}
	for i = 1, 1 do
		if (nLevel >= tbSkill[i][2] and HaveMagic(tbSkill[i][1]) == -1) then
			AddMagic(tbSkill[i][1])
			Msg2Player("学会峨嵋技能："..tbSkill[i][3])
		end
	end
end;
