--西南北区 唐门 卖兵器的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld37 = GetByte(GetTask(37),1)
	if (GetFaction() == "唐门") or (Uworld37 == 127) then
		Say("Những binh khí này đều do 'Phòng ám khí' và 'Phòng hỏa khí' bổn môn ta chế tạo, không ở nơi nào có!", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Môn chủ có lệnh, binh khí của bổn môn không thể bán cho người ngoài!")
	end
end;

function yes()
Sale(54)
end;

function no()
end;
