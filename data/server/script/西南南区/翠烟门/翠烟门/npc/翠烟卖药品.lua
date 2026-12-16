--翠烟门 卖药的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld36 = GetByte(GetTask(36),2)
	if (GetFaction() == "翠烟门") or (Uworld36 == 127) then
		Say("Trang bị càng nhiều dược liệu quý thì càng có ích", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Môn chủ có lệnh, Dược liệu của bổn môn chỉ dành cho tỷ muội đồng môn.")
	end
end;

function yes()
Sale(68)
end;

function no()
end;
