function main()
	if (GetFaction() == "峨嵋派") then
		LearnSkills()
		Say("妙隐：本派武艺循序渐进，修为到了贫尼自会传授，你好生修行，莫生懈怠。", 0)
	else
		Say("妙隐：阿弥陀佛，施主来到前殿，不知有何指教？", 0)
	end
end;

function LearnSkills()
	local nLevel = GetLevel()
	local tbSkill = {
		{77, 10, "峨嵋剑法"},
		{79, 10, "峨嵋掌法"},
		{81, 10, "秋风叶"},
		{83, 20, "望月"},
		{84, 20, "风雨飘香"},
		{85, 30, "一叶知秋"},
		{86, 30, "流水"},
		{87, 30, "冰心诀"},
		{88, 40, "不灭不绝"},
		{89, 40, "梦蝶"},
		{90, 40, "迷踪幻影"},
		{91, 50, "佛光普照"},
		{93, 50, "慈航普渡"},
		{92, 60, "佛心慈佑"},
	}
	for i = 1, 14 do
		if (nLevel >= tbSkill[i][2] and HaveMagic(tbSkill[i][1]) == -1) then
			AddMagic(tbSkill[i][1])
			Msg2Player("学会峨嵋技能："..tbSkill[i][3])
		end
	end
end;
