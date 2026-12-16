--中原南区 武当派 卖药的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld31 = GetByte(GetTask(31),1)
	if (GetFaction() == "武当派") or (Uworld31 == 127) then
		Say("Các lọai thuốc này đều dùng thảo dược sinh trưởng trên Võ Đang sơn chế thành, có thể cầm máu chữa thương, lại có thể tăng cường sức khỏe.", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Chưởng môn có lệnh,dược phẩm bổn giáo chỉ có thể bán cho môn hạ Võ Đang.")
	end
end;

function yes()
Sale(65);  			
end;

function no()
end;






