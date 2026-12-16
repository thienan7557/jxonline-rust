--昆仑派 卖药的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld31 = GetByte(GetTask(31),2)
	if (GetFaction() == "昆仑派") or (Uworld31 == 127) then
		Say("Tiên Đơn Thánh dược, Đạo Gia chính thống tiên đơn đều đã ở đây cả. ", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Chưởng môn có lệnh: Dược phẩm chỉ được bán cho đồng môn.")
	end
end;

function yes()
Sale(77)
end;

function no()
end;
