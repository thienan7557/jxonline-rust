function main()
	if (GetFaction() == "丐帮") then
		LearnSkills()
		Say("何人我：本帮武艺须随修为精进方可传授，你好好历练，莫辜负帮中兄弟。", 0)
	else
		Say("何人我：丐帮弟子遍布天下，你找老叫化有什么事吗？", 0)
	end
end;

function LearnSkills()
	local nLevel = GetLevel()
	local tbSkill = {
		{115, 10, "丐帮棒法"},
		{116, 10, "丐帮拳法"},
		{117, 10, "投石问路"},
		{118, 10, "孤木遁雷"},
		{119, 20, "沿门托钵"},
		{120, 20, "奔流到海"},
		{121, 20, "妙手空空"},
		{123, 30, "奎木星照"},
		{124, 30, "打狗阵"},
		{125, 40, "天下无狗"},
		{126, 40, "金乌映雪"},
		{127, 40, "滑不留手"},
		{129, 50, "化险为夷"},
		{130, 50, "醉蝶狂舞"},
		{128, 60, "亢龙有悔"},
	}
	for i = 1, 15 do
		if (nLevel >= tbSkill[i][2] and HaveMagic(tbSkill[i][1]) == -1) then
			AddMagic(tbSkill[i][1])
			Msg2Player("学会丐帮技能："..tbSkill[i][3])
		end
	end
end;
