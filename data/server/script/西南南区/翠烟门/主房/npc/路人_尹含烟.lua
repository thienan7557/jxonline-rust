function main()
	if (GetFaction() == "翠烟门") then
		LearnSkills()
		Say("尹含烟：本门武艺须随修为精进方可传授，你好生修炼，莫负师门期望。", 0)
	else
		Say("尹含烟：这里是本门主房，外人不便久留，请问有什么事吗？", 0)
	end
end;

function LearnSkills()
	local nLevel = GetLevel()
	local tbSkill = {
		{95, 10, "翠烟刀法"},
		{96, 10, "翠烟剑法"},
		{97, 10, "碧烟刀法"},
		{100, 10, "护体寒冰"},
		{101, 10, "治疗术"},
		{103, 20, "千里冰封"},
		{104, 20, "冰魂"},
		{105, 30, "雨打梨花"},
		{106, 30, "冰踪雾影"},
		{107, 30, "摄心术"},
		{108, 40, "牧野流星"},
		{109, 40, "雪影"},
		{110, 40, "五行遁"},
		{112, 50, "碧海潮生b"},
		{113, 50, "浮云散雪"},
		{114, 50, "冰骨雪心"},
	}
	for i = 1, 16 do
		if (nLevel >= tbSkill[i][2] and HaveMagic(tbSkill[i][1]) == -1) then
			AddMagic(tbSkill[i][1])
			Msg2Player("学会翠烟技能："..tbSkill[i][3])
		end
	end
end;
