--中原南区 武当派 卖装备的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld31 = GetByte(GetTask(31),1)
	if (GetFaction() == "武当派") or (Uworld31 == 127) then
		Say("Đạo bào đẹp ai mà không thích? Lựa một cái đi?", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Chưởng môn có lệnh, các trang bị của bổn giáo chỉ có thể bán cho đệ tử Võ Đang.")
	end
end;

function yes()
Sale(64)
end;

function no()
end;
