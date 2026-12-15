--两湖区 巴陵县 少林罗汉对话

function main(sel)

if (GetFaction() ~= "") then
	if (GetFaction() == "峨嵋派") then
		Say("少林罗汉：贵派清晓师太精通佛学，武艺高强，小僧仰慕已久！", 0)
	end
	if (GetFaction() == "翠烟门") then
		Say("少林罗汉：贵门以舞练武，婉转而精妙！小僧佩服之至！", 0)
	end
	if (GetFaction() == "唐门") then
		Say("少林罗汉：听说唐门将暗器化为明器，出手神乎其神！在下十分佩服！", 0)
	end
	if (GetFaction() == "五毒教") then
		Say("少林罗汉：贵派毒门天下皆恶！贫僧冒昧劝你们修习佛法，回头是岸！", 0)
	end
	if (GetFaction() == "天王帮") then
		Say("少林罗汉：听说金国正欲将贵帮连根拔除！还请诸位万分谨慎！", 0)
	end
	if (GetFaction() == "少林派") then
		Say("少林罗汉：师弟！师父又派你下山了吗？", 0)
	end
	if (GetFaction() == "武当派") then
		Say("少林罗汉：请代贫僧向道一真人问好！有机会定当前去请教！", 0)
	end
	if (GetFaction() == "昆仑派") then
		Say("少林罗汉：习武之人最忌好名与嫉妒！阿弥陀佛！", 0)
	end
	if (GetFaction() == "天忍教") then
		Say("少林罗汉：贵教虽受金国庇护，但江湖自有江湖的规矩，岂能想做什么就做什么。", 0)
	end
	if (GetFaction() == "丐帮") then
		Say("少林罗汉：在贵帮的领导下，百姓过上了安宁幸福的日子！万分佩服！佩服！", 0)
	end
else
	UTask_x = GetTask(7)
	if (UTask_x == 0) then
		Talk(1, "enroll_select", "少林罗汉：少林派一向被视为武林第一门派，号称中原武林的泰山北斗。")
	return
	end
	if (UTask_x == 70) then
		Say("少林罗汉：原来是同门师兄弟！不知近来如何？", 0)
	return
	end
	Say("少林罗汉：只要完成入门任务，就能与我们成为好兄弟！", 0)
end;

end;



function enroll_select()
if (GetSeries() ~= 0) then
	Say("少林罗汉：你的五行与我们金系不同！来这里做什么？去论坛多学习学习吧！", 0)
else
	if ((GetLevel() >= 10) and (HaveMagic(29) == -1)) then
		Say("少林罗汉：少林果然不愧是名门正派！兄弟可愿加入本派？", 2, "加入少林派/go", "让我再仔细想想/no")
	else
		Say("少林罗汉：你的根基还差得远！先去多加历练，到了十级再来找我！", 0)
	end
end;
end;

function no()
end;


function go()
SetRevPos(103,51)
SetTask(7, 10)
SetFaction("少林派")
SetCamp(1)
SetCurCamp(1)
SetRank(1)
AddMagic(14)
AddMagic(10)
Msg2Player("欢迎你加入少林派，成为扫地僧！学会行龙不雨、金刚伏魔。")
NewWorld(103, 1845, 2983)
end;
