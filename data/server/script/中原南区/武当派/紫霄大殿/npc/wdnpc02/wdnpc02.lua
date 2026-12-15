function main()
	if (GetFaction() == "武当派") then
		LearnSkills()
		Say("道一真人：武当武艺循序渐进，修为到了，贫道自会传授，你好生修行。", 0)
	else
		Say("道一真人：学道须走正道方能有成，施主有何见教？", 0)
	end
end;

function LearnSkills()
	local nLevel = GetLevel()
	local tbSkill = {
		{151, 10, "武当剑法"},
		{152, 10, "武当拳法"},
		{153, 10, "怒雷指"},
		{154, 10, "阴阳气"},
		{155, 20, "沧海明月"},
		{156, 20, "纯阳心法"},
		{157, 20, "坐忘无我"},
		{158, 30, "剑飞惊天"},
		{159, 30, "七星阵"},
		{160, 30, "梯云纵"},
		{161, 40, "两仪心法"},
		{162, 40, "玄一无象"},
		{163, 40, "人剑合一"},
		{164, 50, "剥及而复"},
		{165, 50, "无我无剑"},
		{166, 60, "太极神功"},
	}
	for i = 1, 16 do
		if (nLevel >= tbSkill[i][2] and HaveMagic(tbSkill[i][1]) == -1) then
			AddMagic(tbSkill[i][1])
			Msg2Player("学会武当技能："..tbSkill[i][3])
		end
	end
end;
