--中原北区 宋金战场 宋军军医
--苏宇

function main(sel)
	if (GetCurCamp() == 1) then
		Say("Tráng sĩ nên mua ít thương dược phòng thân! Chiến trường sinh tử khó lường!", 2, "Mua thuốc /yes", "Không mua/no")
	else
		Talk(1,"","Người đâu! Mau đến bắt gian tế!")
	end
end;

function yes()
Sale(53)
end;

function no()
end;