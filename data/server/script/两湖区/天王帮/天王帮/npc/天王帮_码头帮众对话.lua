--两湖区 天王帮 码头帮众对话

function main(sel)
	UTask_tw = GetTask(3);
	if (UTask_tw >= 60*256+20) and (GetFaction() == "天王帮") then
		Say("Muốn rời đảo đi đâu?", 3, "Ba Lăng huyện/yes", "Thanh Loa đảo/yes1", "Không rời đảo /no")
	else
		Say("Muốn rời đảo đi đâu?", 2, "Ba Lăng huyện/yes", "Không rời đảo /no")
	end
end;

function yes()
	if (GetFaction() == "天王帮") then						--如果玩家是天王帮弟子，坐船不收钱
		Say("Huynh đệ! Ngồi chắc nhé!", 2, "Được rồi! /ok1","Đợi đã, hãy khoan đi! /no")
	else
		Say("Không phải huynh đệ bổn bang, ngồi thuyền không thể miễn phí.", 2, "Được. /ok2","Đợi đã, hãy khoan đi! /no")
	end
end;

function yes1()
--	if (GetFaction() == "天王帮") then						--如果玩家是天王帮弟子，坐船不收钱
		Say("Thanh La Đảo không phải là nơi dễ vào! Ngươi chuẩn bị sẵn sàng chưa?", 2, "Chuẩn bị xong rồi /ok3","Chuẩn bị lại một chút /no")
--	else
--		Say("天王帮众：不是本帮兄弟，坐船可不是免费的。", 2, "好吧/ok4","等等，先不去了/no")
--	end
end;

function no()
end;

function ok1()
NewWorld(53, 1793, 3159)						--回巴陵县
SetFightState(1)							--转换为战斗状态
end;

function ok2()
if (GetCash() >= 100) then						--参考值
	Pay(100)
	NewWorld(53, 1793, 3159)					--回巴陵县
	SetFightState(1)						--转换为战斗状态
else
	Say("Không tiền mà đòi đi lung tung! Ngươi mới ra giang hồ à?", 0)		
end;
end;

function ok3()
NewWorld(68, 1634, 3242)						--去青螺岛
SetFightState(1)							--转换为战斗状态
end;

function ok4()
if (GetCash() >= 500) then						--参考值
	Pay(500)
	NewWorld(68, 1634, 3242)					--去青螺岛
	SetFightState(1)						--转换为战斗状态
else
	Say("Không tiền mà đòi đi lung tung!", 0)		
end;
end;
