--中原北区 天忍教 卖药的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld30 = GetByte(GetTask(30),1)
	if (GetFaction() == "天忍教") or (Uworld30 == 127) then
		Say("Y thuật của Đại Kim chúng ta không thua kém gì nhà Tống, danh y, hảo dược đều không thiếu… ", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Giáo chủ có lệnh, thuốc của bổn giáo chỉ bán cho các đệ tử trung thành.")
	end
end;

function yes()
Sale(62)
end;

function no()
end;
