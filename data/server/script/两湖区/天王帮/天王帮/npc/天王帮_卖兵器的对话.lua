--两湖区 天王帮 卖兵器的帮众对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld38 = GetByte(GetTask(38),1)
	if (GetFaction() == "天王帮") or (Uworld38 == 127) then
		Say("Xem binh khí Thiên Vương bang do chúng ta tự chế tạo đây!", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Bang chủ có lệnh: binh khí của bổn bang chỉ bán cho huynh đệ đồng môn")
	end
end;

function yes()
Sale(57);  			
end;

function no()
end;






