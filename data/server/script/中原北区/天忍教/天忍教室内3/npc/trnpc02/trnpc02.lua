function main()
	if (GetFaction() == "天忍教") then
		LearnSkills()
		Say("火堂堂主：本教功夫须随修为精进方可传授，你好生修炼，莫让本教失望。", 0)
	else
		Say("火堂堂主：唯有强者才能在世间生存，弱肉强食，你不必怨怼他人。", 0)
	end
end;

function LearnSkills()
	local nLevel = GetLevel()
	local tbSkill = {
		{131, 10, "天忍刀法"},
		{132, 10, "天忍矛法"},
		{134, 10, "天忍锤法"},
		{135, 10, "残阳如血"},
		{136, 10, "火莲焚华"},
		{137, 10, "幻影飞狐"},
		{138, 20, "推山填海"},
		{139, 20, "浑水摸鱼"},
		{140, 20, "飞鸿无迹"},
		{141, 30, "烈火情天"},
		{142, 30, "偷天换日"},
		{143, 30, "厉魔夺魂"},
		{144, 30, "明尊本生"},
		{145, 40, "弹指烈焰"},
		{146, 40, "五行阵"},
		{147, 40, "玄冥吸星"},
		{148, 50, "七杀神拳"},
		{149, 50, "蚀骨血刃"},
	}
	for i = 1, 18 do
		if (nLevel >= tbSkill[i][2] and HaveMagic(tbSkill[i][1]) == -1) then
			AddMagic(tbSkill[i][1])
			Msg2Player("学会天忍技能："..tbSkill[i][3])
		end
	end
end;
