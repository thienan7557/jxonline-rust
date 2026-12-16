--中原北区 宋金战场 宋军重生点军医
--李欣 2004-10-14

function main(sel)
if (GetCurCamp() == 1) then
	SetFightState(0)
	Say("Tráng sĩ nên mua ít thương dược phòng thân! Chiến trường sinh tử khó lường!", 2, "Mua thuốc /yes", "Không mua/no")
else
	Talk(1,"","Người đâu! Mau đến bắt gian tế!")
end;
end;

function yes()
Sale(53)
end;

function no()
end;