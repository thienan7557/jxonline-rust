--两湖区 巴陵县 丐帮三袋弟子对话

function main(sel)

if (GetFaction() ~= "") then
	if (GetFaction() == "峨嵋派") then
		Say("丐帮三袋弟子：叫花子早就仰慕峨嵋剑法。今日得见女侠，真是如愿以偿！", 0)
	end
	if (GetFaction() == "翠烟门") then
		Say("丐帮三袋弟子：久闻翠烟门的姑娘们美若天仙，这位姑娘能赏叫花子几个酒钱吗？", 0)
	end
	if (GetFaction() == "唐门") then
		Say("丐帮三袋弟子：唐门暗器令许多人闻名色变。贵门的刀法也毫不逊色！", 0)
	end
	if (GetFaction() == "五毒教") then
		Say("丐帮三袋弟子：自古邪正分明，你们这些用毒的小人也敢夸耀名头？", 0)
	end
	if (GetFaction() == "天王帮") then
		Say("丐帮三袋弟子：本帮与贵帮并称天下两大帮，咱们该多多互助，共同称雄武林！哈！哈！哈！", 0)
	end
	if (GetFaction() == "少林派") then
		Say("丐帮三袋弟子：贵派为了中原武林的存亡，敢与强大的金国对抗！叫花子万分佩服", 0)
	end
	if (GetFaction() == "武当派") then
		Say("丐帮三袋弟子：武当侠客名满天下，不愧是名门正派！请让叫花子向道一真人和各位道长问好！", 0)
	end
	if (GetFaction() == "昆仑派") then
		Say("丐帮三袋弟子：原来是昆仑派的弟子。难怪骨骼清奇！果然是英才！", 0)
	end
	if (GetFaction() == "天忍教") then
		Say("丐帮三袋弟子：虽然贵派是主，但丐帮与天忍向来势不两立。咱们不必多言。沙场上见！", 0)
	end
	if (GetFaction() == "丐帮") then
		Say("丐帮三袋弟子：有什么话要对帮主说吗？还是要我送你回总坛？", 0)
	end
else
	UTask_x = GetTask(8)
	if (UTask_x == 0) then
		Talk(1, "enroll_select", "丐帮三袋弟子：本帮号称天下第一帮，名震江湖。人才济济，卧虎藏龙，代代都有")
	return
	end
	if (UTask_x == 70) then
		Say("丐帮三袋弟子：好久不见！大家都很想念你！大侠近来可好？", 0)
	return
	end
	Say("丐帮三袋弟子：大侠正在扬州执行入门任务，不宜拖延太久！", 0)
end;

end;



function enroll_select()
if (GetSeries() ~= 3) then
	Say("丐帮三袋弟子：你的五行与我们火系不同！来这里做什么？去论坛多学习学习吧！", 0)
else
	if ((GetLevel() >= 10)) then
		Say("丐帮三袋弟子：有兴趣加入丐帮吗？大家有饭同吃，有酒同喝！", 2, "加入丐帮/go", "让我再仔细想想/no")
	else
		Say("丐帮三袋弟子：你的根基还差得远！先去多加历练，到了十级再来找我！", 0)
	end
end;
end;

function no()
end;


function go()
SetRevPos(115,53)
SetTask(8, 10)
SetFaction("丐帮")
SetCamp(1)
SetCurCamp(1)
SetRank(37)
AddMagic(122)
AddMagic(119)
Msg2Player("欢迎你加入丐帮，成为无袋弟子！学会见人伸手、沿门托钵。")
NewWorld(115, 1501, 3672)
end;
