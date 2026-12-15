function main()
	if (GetFaction() == "天王帮") then
		LearnSkills()
		Say("王佐：本帮武艺须随修为精进方可传授，你好生修炼，功力到了自然能学到更多。", 0)
	else
		Say("王佐：老夫视帮众如同骨肉，外人若想伤我天王帮兄弟，老夫绝不轻饶！", 0)
	end
end;

function LearnSkills()
	local nLevel = GetLevel()
	local tbSkill = {
		{23, 10, "天王枪法"},
		{24, 10, "天王刀法"},
		{26, 10, "天王锤法"},
		{29, 10, "斩龙决"},
		{30, 10, "回风落雁"},
		{31, 20, "行云决"},
		{32, 20, "无心斩"},
		{33, 20, "静心决"},
		{34, 30, "惊雷斩"},
		{35, 30, "阳关三叠"},
		{36, 30, "天王战意"},
		{37, 40, "泼风斩"},
		{38, 40, "盘古九式"},
		{39, 40, "沾衣十八跌"},
		{40, 50, "断魂刺"},
		{41, 50, "血战八方"},
		{42, 60, "金钟罩"},
	}
	for i = 1, 17 do
		if (nLevel >= tbSkill[i][2] and HaveMagic(tbSkill[i][1]) == -1) then
			AddMagic(tbSkill[i][1])
			Msg2Player("学会天王技能："..tbSkill[i][3])
		end
	end
end;
