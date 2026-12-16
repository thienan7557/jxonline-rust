--五毒教 卖装备的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld37 = GetByte(GetTask(37),2)
	if (GetFaction() == "五毒教") or (Uworld37 == 127) then
		Say("Chúng ta đừng quá quan trọng về những thứ này. Trang bị tối thượng nhất chính là sự ứng phó linh hoạt.", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Giáo chủ có lệnh: trang bị của môn phái không được bán cho người ngoài")
	end
end;

function yes()
	Sale(79)
end;

function no()
end;
