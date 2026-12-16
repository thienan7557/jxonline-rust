--西南北区 唐门 卖药的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld37 = GetByte(GetTask(37),1)
	if (GetFaction() == "唐门") or (Uworld37 == 127) then
		Say(" thuật của Tuyệt Xuân Tẩu bổn môn có thể nói là độc bộ thiên hạ. Tuyệt Xuân Tẩu điều chế những dược hoàn này.", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Môn chủ có lệnh, dược phẩm của bổn môn không thể bán cho người ngoài!")
	end
end;

function yes()
Sale(56)
end;

function no()
end;
