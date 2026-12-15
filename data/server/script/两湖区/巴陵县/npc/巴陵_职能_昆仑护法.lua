--两湖区 巴陵县 昆仑护法对话

function main(sel)

if (GetFaction() ~= "") then
	if (GetFaction() == "峨嵋派") then
		Say("昆仑护法：女流之辈就该学着相夫教子！舞剑弄棒成何体统！真是世风日下！", 0)
	end
	if (GetFaction() == "翠烟门") then
		Say("昆仑护法：果然是美人！西北苦寒之地的人哪里比得上！", 0)
	end
	if (GetFaction() == "唐门") then
		Say("昆仑护法：唐门暗器怎能与我们天尊的咒术道法相比！", 0)
	end
	if (GetFaction() == "五毒教") then
		Say("昆仑护法：啊！邪魔外道竟敢出现在这里！看老爷我的宝剑！", 0)
	end
	if (GetFaction() == "天王帮") then
		Say("昆仑护法：天王帮眼下虽然强盛，却是女流领导！终有一天会败光基业", 0)
	end
	if (GetFaction() == "少林派") then
		Say("昆仑护法：人人都说少林是武学正宗，可哪里比得上我昆仑的天师道术？", 0)
	end
	if (GetFaction() == "武当派") then
		Say("昆仑护法：咱们两派同属道家！何必争个高低！", 0)
	end
	if (GetFaction() == "昆仑派") then
		Say("昆仑护法：外面的世界很美好，不像西北这般苦寒之地！想回去吗？", 0)
	end
	if (GetFaction() == "天忍教") then
		Say("昆仑护法：灭尽金狗是我毕生的本分！来，尝尝老爷我的一剑！", 0)
	end
	if (GetFaction() == "丐帮") then
		Say("昆仑护法：丐帮英雄！哼！其实不过是一群乌合之众！", 0)
	end
else
	UTask_x = GetTask(9)
	if (UTask_x == 0) then
		Talk(1, "enroll_select", "昆仑护法：昆仑派远在西域，与中原少有往来。历经数代掌门，渐渐成为一大门派。")
	return
	end
	if (UTask_x == 70) then
		Say("昆仑护法：听说你下山之后立了些功名，还记得我们这些师弟师妹吗？", 0)
	return
	end
	Say("昆仑护法：本派不收懒惰之人！先完成入门任务，再作打算！", 0)
end;

end;



function enroll_select()
if (GetSeries() ~= 4) then
	Say("昆仑护法：你的五行与我们不同！来这里做什么？去论坛多学习学习吧！", 0)
else
	if ((GetLevel() >= 10)) then
		Say("昆仑护法：本门精通道咒剑术。武当那帮人算什么东西！想加入本派吗？", 2, "加入昆仑派/go", "让我再仔细想想/no")
	else
		Say("昆仑护法：你的根基太差了！练到十级再来找我吧！", 0)
	end
end;
end;

function no()
end;


function go()
SetRevPos(131,57)
SetTask(9, 10)
SetFaction("昆仑派")
SetCamp(3)
SetCurCamp(3)
SetRank(19)
AddMagic(169)
AddMagic(179)
Msg2Player("欢迎你加入昆仑派。成为拂尘弟子！学会呼风法、狂雷震地。")
NewWorld(131, 1582, 3175)
end;
