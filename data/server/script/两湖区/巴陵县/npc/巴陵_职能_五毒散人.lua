--两湖区 巴陵县 五毒散人对话

function main(sel)

if (GetFaction() ~= "") then
	if (GetFaction() == "峨嵋派") then
		Say("五毒散人：臭尼姑！真是晦气！走来走去的！呸呸呸！大吉大利！", 0)
	end
	if (GetFaction() == "翠烟门") then
		Say("五毒散人：小美人！来看哥哥吗？让我亲一个！嘻嘻！", 0)
	end
	if (GetFaction() == "唐门") then
		Say("五毒散人：别以为你们的飞刀天下第一，本教的毒术无形无影，杀人只在眨眼之间！", 0)
	end
	if (GetFaction() == "五毒教") then
		Say("五毒散人：听说山上刚来了一对俊男靓女，你急着去看吧？嘿！嘿！嘿！", 0)
	end
	if (GetFaction() == "天王帮") then
		Say("五毒散人：与大金为敌不会有好下场！迟早金国会平定中原，到时你们后悔也晚了！", 0)
	end
	if (GetFaction() == "少林派") then
		Say("五毒散人：你们这些秃驴身在金国，魂却向着南朝！若落在我手里，叫你们片甲不留！哈！哈！哈！", 0)
	end
	if (GetFaction() == "武当派") then
		Say("五毒散人：武当大侠又想来指教在下吗？真是可笑！", 0)
	end
	if (GetFaction() == "昆仑派") then
		Say("五毒散人：你们真是不识时务！凭你们的力量也想与大金对抗吗？", 0)
	end
	if (GetFaction() == "天忍教") then
		Say("五毒散人：咱们两派联盟，南攻北击，这锦绣河山迟早都是我们的！哈！哈！哈！", 0)
	end
	if (GetFaction() == "丐帮") then
		Say("五毒散人：臭叫花子！滚开！别弄脏了大爷的衣服！", 0)
	end
else
	UTask_x = GetTask(10)
	if (UTask_x == 0) then
		Talk(1, "enroll_select", "五毒散人：五毒教如今正当兴盛，又联合天忍教协助大金南下！日后荣华富贵共享！")
	return
	end
	if (UTask_x == 70) then
		Say("五毒散人：好久不见！看来你近来比从前强多了", 0)
	return
	end
	Say("五毒散人：只要完成入门任务，你就能光荣地成为本派弟子", 0)
end;

end;



function enroll_select()
if (GetSeries() ~= 1) then
	Say("五毒散人：你的五行与我们木系不同！来这里做什么？去论坛多学习学习吧！", 0)
else
	if ((GetLevel() >= 10)) then
		Say("五毒散人：怎么样？想加入本教吗？", 2, "加入五毒教/go", "让我再仔细想想/no")
	else
		Say("五毒散人：你的根基还差得远！先去多加历练，到了十级再来找我！", 0)
	end
end;
end;

function no()
end;


function go()
SetRevPos(183,70)
SetTask(10, 10)
SetFaction("五毒教")
SetCamp(2)
SetCurCamp(2)
SetRank(49)
AddMagic(63)
AddMagic(65)
Msg2Player("欢迎你加入五毒教，成为五毒童子！学会毒砂掌、血刀毒杀。")
NewWorld(183, 1746, 2673)
end;
