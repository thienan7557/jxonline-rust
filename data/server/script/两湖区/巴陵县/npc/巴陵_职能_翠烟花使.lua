--两湖区 巴陵县 翠烟花使对话

function main(sel)

if (GetFaction() ~= "") then
	if (GetFaction() == "峨嵋派") then
		Say("翠烟花使：如花似玉的人儿，偏要日日面对青灯古佛！我就是不喜欢你们这一点！", 0)
	end
	if (GetFaction() == "翠烟门") then
		Say("翠烟花使：妹妹又偷偷跑出去玩了吗？", 0)
	end
	if (GetFaction() == "唐门") then
		Say("翠烟花使：咱们两派联盟，不必再起纷争！岂不是一桩喜事？", 0)
	end
	if (GetFaction() == "五毒教") then
		Say("翠烟花使：我最讨厌那些偷偷下毒害人的家伙！哎！我不是说你！", 0)
	end
	if (GetFaction() == "天王帮") then
		Say("翠烟花使：你们天王帮的杨瑛还比不上我姐姐，天下男人果然没一个好东西！", 0)
	end
	if (GetFaction() == "少林派") then
		Say("翠烟花使：和尚怎么跑到女儿家这里来了？！", 0)
	end
	if (GetFaction() == "武当派") then
		Say("翠烟花使：贵派以侠义为重，却不知单思南知不知羞耻，竟一直缠着我们貌美的师姐", 0)
	end
	if (GetFaction() == "昆仑派") then
		Say("翠烟花使：昆仑派发展神速！小女子十分仰慕！", 0)
	end
	if (GetFaction() == "天忍教") then
		Say("翠烟花使：谁当皇帝都随他去！但你们屠戮生灵，本姑娘绝不放过！", 0)
	end
	if (GetFaction() == "丐帮") then
		Talk(2, "", "翠烟花使：大侠！别过来！", "啊！跳蚤！！！")
	end
else
	UTask_x = GetTask(6)
	if (UTask_x == 0) then
		Talk(1, "enroll_select", "翠烟花使：咱们翠烟门虽然全是女子，但武艺以“轻、快、奇、美”名扬江湖。姐妹同心！江湖上没人敢小看。")
	return
	end
	if (UTask_x == 70) then
		Say("翠烟花使：姐姐为什么要出师呢！留在这里自由自在，不是很快活吗！？", 0)
	return
	end
	Say("翠烟花使：妹妹接了入门任务这么久还没完成！只要通过花魁阵的考验，咱们就是好姐妹", 0)
end;

end;



function enroll_select()
if (GetSeries() ~= 2) then
	Say("翠烟花使：你的五行与我们不同！来这里做什么？去论坛多学习学习吧！", 0)
else
	if ((GetLevel() >= 10)) then
		Say("翠烟花使：妹妹想加入咱们翠烟门吗？", 2, "加入翠烟门/go", "让我再仔细想想/no")
	else
		Say("翠烟花使：妹妹先把基础练好，到了<color=Red>十级<color>咱们就是一家姐妹！", 0)
	end
end;
end;

function no()
end;


function go()
SetRevPos(154,61)
SetTask(6, 10)
SetFaction("翠烟门")
SetCamp(3)
SetCurCamp(3)
SetRank(31)
AddMagic(99)
AddMagic(102)
Msg2Player("欢迎你加入翠烟门！成为花婢。学会风花雪月、风卷残雪。")
NewWorld(154, 403, 1361)
end;
