-- 翠烟门 翠烟门弟子1 入门任务
-- by：Dan_Deng(2003-07-25)

function main()
	UTask_cy = GetTask(6)
	Uworld36 = GetByte(GetTask(36),2)
	if (Uworld36 == 10) then		--入门任务进行中
		Talk(1,"U36_enter","Sau khi vào trận, nhận được Hoa Tình, đến <color=Red>lối ra của Hoa Khôi<color> giao cho Sư tỷ là được.")
	elseif (Uworld36 == 0) and (GetLevel() >=10) and (GetFaction() ~= "翠烟门") then		--入门任务
		Say("Theo môn quy, muốn trở thành đệ tử ký danh phải qua <color=Red>Hoa Khôi trận<color>, dựa vào sự dũng cảm và tài trí lấy được <color=Green>Hoa Tình<color>, ngươi có muốn thử không?",2,"Được, để ta thử /enroll_yes","Không, ta chỉ đến tham quan. /no")
	elseif (GetFaction() == "翠烟门") then			-- 同门
		Say("Sư muội muốn đến Hoa Khôi trận luyện công à?",2,"Đúng vậy, xin tỷ hãy để cho muội vào /U36_enter","Ta chỉ đến thăm tỷ /no")
	elseif (UTask_cy == 70*256) then
		Talk(1,"","Sư tỷ lần này về là để thăm viếng các tỷ muội, có gì thay đổi không?")
	else
		Talk(1,"","Hoan nghênh tôn khách giá lâm, xin đi vào con đường bên cạnh Hoa Khôi trận.")
	end
end;

function enroll_yes()
	Talk(1, "U36_enter", "ở đây là <color=Red>cổng vào<color>. Sau khi vào trận lấy được Hoa Tình đến Hoa Khôi trận giao cho Sư tỷ là được.")
	Uworld36 = SetByte(GetTask(36),2,10)
	SetTask(36,Uworld36)
	AddNote("Tiếp nhận nhiệm vụ Hoa Khôi trận tiến vào Hoa Khôi trận và lấy được Hoa Tình mang giao cho đệ tử Thúy Yên môn ở lối ra ")
	Msg2Player("Tiếp nhận nhiệm vụ Hoa Khôi trận tiến vào Hoa Khôi trận và lấy được Hoa Tình mang giao cho đệ tử Thúy Yên môn ở lối ra ")
end;

function U36_enter()
--	SetPos(207,1693)
	SetPos(210,1622)
end

function no()
end;
