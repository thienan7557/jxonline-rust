--西南北区 唐门 卖装备的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld37 = GetByte(GetTask(37),1)
	if (GetFaction() == "唐门") or (Uworld37 == 127) then
		Say("Đệ tử bổn môn thân pháp nhanh nhẹn, thích hợp trang bị những vũ khí nhỏ gọn!", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Môn chủ có lệnh: trang bị môn phái chỉ bán cho tỷ muội đồng môn!")
	end
end;

function yes()
Sale(55)
end;

function no()
end;
