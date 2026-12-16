--翠烟门 卖装备的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld36 = GetByte(GetTask(36),2)
	if (GetFaction() == "翠烟门") or (Uworld36 == 127) then
		Say("Muốn xem các tỷ muội tự tay dệt vải không? Bên ngoài không mua được đâu.", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Môn chủ có lệnh, trang bị của bổn môn chỉ bán cho Tỷ muội đồng môn.")
	end
end;

function yes()
Sale(67)
end;

function no()
end;
