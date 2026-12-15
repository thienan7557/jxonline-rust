function main()
	if (GetFaction() == "五毒教") then
		LearnSkills()
		Say("桑珠：本教毒功须随修为精进方可传授，你好生修炼，莫要辜负教中栽培。", 0)
	else
		Say("桑珠：墨蛛寨乃本教重地，外人休得擅闯，还不快走！", 0)
	end
end;

function LearnSkills()
	local nLevel = GetLevel()
	local tbSkill = {
		{60, 10, "五毒刀法"},
		{61, 10, "五毒棒法"},
		{62, 10, "五毒掌法"},
		{64, 10, "冰蓝玄晶"},
		{66, 20, "杂难药经"},
		{67, 20, "雷动九天"},
		{68, 30, "幽冥骷髅"},
		{69, 30, "无形蛊"},
		{70, 30, "赤炎蚀天"},
		{71, 40, "天罡地煞手"},
		{72, 40, "穿心毒刺"},
		{73, 40, "万蛊蚀心"},
		{74, 50, "朱蛤青冥"},
		{75, 50, "五毒奇经"},
		{76, 60, "移花接玉"},
	}
	for i = 1, 15 do
		if (nLevel >= tbSkill[i][2] and HaveMagic(tbSkill[i][1]) == -1) then
			AddMagic(tbSkill[i][1])
			Msg2Player("学会五毒技能："..tbSkill[i][3])
		end
	end
end;
