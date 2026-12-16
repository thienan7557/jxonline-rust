--中原北区 汴京府 城门卫兵4对话（少林入门任务）
-- by：Dan_Deng(2003-08-01)

Include("\\script\\global\\map_helper.lua")
npc_name = "Vệ binh Thành môn"

function default_talk()
	Uworld38 = GetByte(GetTask(38),2)
	if ((Uworld38 == 10) and (HaveItem(121) == 0)) then		--入门任务进行中
		Say("Ngươi ăn gan hùm mật gấu rồi hả? Tội làm náo động nha môn ngươi không gánh nổi đâu.",4,"Ngươi phải phục tùng mệnh lệnh ở đây vô điều kiện /enroll_S1_wrong","Những người hành nghiệp vì nước vì dân /enroll_S1_correct","Phổ thiên chi hạ, mạc phi vương thổ, soái thổ chi binh, mạc phi vương thần /enroll_S1_wrong","Tận tâm báo quốc chết cũng không hối hận  /enroll_S1_wrong")
	else
		Talk(1,"","Bọn người Kim không giống người Hán chúng ta! Chúng chẳn biết gì đến chuyện liêm sỉ!")
	end
end;

function enroll_S1_correct()
	Talk(1,"","Xích Đồng khoáng mặc dù không đáng giá gì nhưng cũng xin tặng người làm quà vậy!")
	AddEventItem(121)
	Msg2Player("Nhận được Xích Đồng khoáng")
	AddNote("Trả lời câu hỏi của vệ binh, nhận được Xích Đồng khoáng")
end;

function enroll_S1_wrong()
	Talk(1,"","Bọn người Kim không giống người Hán chúng ta! Chúng chẳn biết gì đến chuyện liêm sỉ!")
end;
