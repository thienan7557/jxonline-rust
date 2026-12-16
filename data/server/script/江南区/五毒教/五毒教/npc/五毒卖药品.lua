--五毒教 卖药的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld37 = GetByte(GetTask(37),2)
	if (GetFaction() == "五毒教") or (Uworld37 == 127) then
		Say("Công phu của bổn phái mặc dù là lấy độc làm chủ. Nhưng mà hảo dược 'diệu thủ hồi xuân' cũng không thiếu. Có muốn xem thử không", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Giáo chủ có lệnh: thuốc của bản phái không được bán cho người ngoài")
	end
end;

function yes()
Sale(80)
end;

function no()
end;
