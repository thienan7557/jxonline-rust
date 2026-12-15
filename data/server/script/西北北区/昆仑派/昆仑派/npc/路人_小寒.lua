function main()
	if (GetFaction() == "昆仑派") then
		LearnSkills()
		Say("小寒：我只是个丫环，不过这些年耳濡目染也学了些本门武艺，你修为够了，我便教给你。", 0)
	else
		Say("小寒：昆仑派里最干净的地方，就是小姐们的闺房了！", 0)
	end
end;

function LearnSkills()
	local nLevel = GetLevel()
	local tbSkill = {
		{167, 10, "昆仑刀法"},
		{168, 10, "昆仑剑法"},
		{169, 10, "呼风法"},
		{170, 10, "大浪蚀空"},
		{171, 10, "清风符"},
		{172, 20, "迅雷咒"},
		{173, 20, "天清地浊"},
		{174, 20, "羁绊符"},
		{175, 20, "欺寒傲雪"},
		{176, 30, "狂风骤电"},
		{177, 30, "百川汇海"},
		{178, 30, "一气三清符"},
		{180, 40, "独犀辟邪"},
		{181, 40, "弃心符"},
		{183, 50, "岁月无情符"},
		{184, 50, "金蝉脱壳"},
		{182, 60, "五雷正法"},
	}
	for i = 1, 17 do
		if (nLevel >= tbSkill[i][2] and HaveMagic(tbSkill[i][1]) == -1) then
			AddMagic(tbSkill[i][1])
			Msg2Player("学会昆仑技能："..tbSkill[i][3])
		end
	end
end;
