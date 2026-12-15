function main()
	if (GetFaction() == "少林派") then
		LearnSkills()
		Say("方丈玄因：阿弥陀佛。本寺武艺须随修为精进方可传授，你潜心修行，功力到了自然能学到更多。", 0)
	else
		Say("方丈玄因：阿弥陀佛，施主与我佛有缘，不知来到方丈禅室有何贵干？", 0)
	end
end;

function LearnSkills()
	local nLevel = GetLevel()
	local tbSkill = {
		{3, 10, "少林剑法"},
		{4, 10, "少林棍法"},
		{5, 10, "少林枪法"},
		{6, 10, "少林刀法"},
		{7, 10, "少林锤法"},
		{8, 10, "少林拳法"},
		{9, 10, "混元一气功"},
		{11, 20, "横扫六合"},
		{12, 20, "金刚护体"},
		{13, 20, "清心梵音"},
		{15, 30, "不动明王咒"},
		{16, 30, "罗汉阵"},
		{17, 40, "龙爪虎抓"},
		{18, 40, "慧眼咒"},
		{19, 50, "摩诃无量"},
		{20, 50, "狮子吼"},
		{21, 60, "易筋经"},
	}
	for i = 1, 17 do
		if (nLevel >= tbSkill[i][2] and HaveMagic(tbSkill[i][1]) == -1) then
			AddMagic(tbSkill[i][1])
			Msg2Player("学会少林技能："..tbSkill[i][3])
		end
	end
end;
