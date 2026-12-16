--昆仑派 卖装备的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld31 = GetByte(GetTask(31),2)
	if (GetFaction() == "昆仑派") or (Uworld31 == 127) then
		Say("Nói đến Thiên Sư Đạo Bào,chế phẩm của bổn phái tất nhiên là thiên hạ đệ nhất,cả Võ Đang cũng phải bắt chước chế tác của bổn phái ", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Chưởng môn có lệnh: trang bị chỉ được bán cho đồng môn.")
	end
end;

function yes()
Sale(76)
end;

function no()
end;
