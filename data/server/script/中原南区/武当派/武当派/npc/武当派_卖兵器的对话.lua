--中原南区 武当派 卖兵器的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld31 = GetByte(GetTask(31),1)
	if (GetFaction() == "武当派") or (Uworld31 == 127) then
		Say("Đệ tử bổn phái sở trường là dùng kiếm, xem xem có bảo kiếm thích hợp cho ngươi dùng không?.....", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Chưởng môn có lệnh, binh khí bổn giáo chỉ có thể bán cho đệ tử Võ Đang.")
	end
end;

function yes()
Sale(63)
end;

function no()
end;
