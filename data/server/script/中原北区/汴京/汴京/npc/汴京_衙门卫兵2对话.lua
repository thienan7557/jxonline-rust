--中原北区 汴京府 衙门卫兵2对话

--function main(sel)
--Say("衙门卫兵：这城中的老百姓早就对我们金人俯首称臣，难道你想闹事不成？", 0);
--end;

--通缉系统专用样例脚本(BlackBay.2003.12.30)

FESTIVAL06_NPCNAME = "<color=yellow>Vệ binh Nha môn:<color>";
Include([[\script\global\路人_衙门卫兵.lua]]);

function main(sel)
    gsoldier_entance();
end;

function main_former()
	--下面这个指令向系统询问当前Player的通缉相关状态信息
	--查询的结果返回以后，系统回调参数中指定的函数名
	--AskRelayForKillerStatus("KillerCallBack")
	Say("Lão bá tánh ở trong thành này đã sớm phục tùng người Kim của chúng ta, lẽ nào ngươi còn muốn làm náo loạn?", 0);
end;

--下面这个函数是查询结果的回调函数，参数个数和顺序不允许改变
function KillerCallBack(RewardMoney, RewardTaskID, CancelMoney, CancelTaskID, OwnCount, MyTaskCount)
	if (RewardMoney > 0) then
		--下面这个函数通知系统玩家已经领取了赏金，注意第一个参数0表示领赏金，第二个参数表示为哪个任务领赏金
		GetTaskMoney(0, RewardTaskID)
		Earn(RewardMoney)
	elseif (CancelMoney > 0) then
		--下面这个函数通知系统玩家已经领取了退回的标的金，注意第一个参数1表示领退金，第二个参数表示为哪个任务领退金
		GetTaskMoney(1, CancelTaskID)
		Earn(CancelMoney)
	elseif (OwnCount + MyTaskCount > 0) then
		Say("Gan ngươi to thế ư? Tội danh xông vào Công đường và Nha môn ngươi gánh nổi không vậy?", 4, "Thiết lập nhiệm vụ truy nã /CreateTask", "Tiếp nhận nhiệm vụ truy nã /QueryTask", "Xem lại nhiệm vụ của mình /ModifyTask", "Không làm gì cả /DoNothing")
	else
		Say("Gan ngươi to thế ư? Tội danh xông vào Công đường và Nha môn ngươi gánh nổi không vậy?", 3, "Thiết lập nhiệm vụ truy nã /CreateTask", "Tiếp nhận nhiệm vụ truy nã /QueryTask", "Không làm gì cả /DoNothing")
	end
end;

function CreateTask()
	--下面这个函数通知客户端打开创建任务的界面
	OpenCreateTask()
end;

function QueryTask()
	--下面这个函数将所有能领取的任务传送给玩家客户端
	OpenAllTask()
end;

function ModifyTask()
	--下面这个函数将所已领取的任务以及已创建的任务传送给玩家客户端
	OpenOwnTask()
end;

function DoNothing()
	Say("Lão bá tánh ở trong thành này đã sớm phục tùng người Kim của chúng ta, lẽ nào ngươi còn muốn làm náo loạn?", 0)
end;