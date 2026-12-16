--description: 新手村_苏忠
--author: wangzg	
--date: 2003/7/22
-- Update: Dan_Deng(2003-08-11)

function main()
	UTask_world43=GetTask(71)
	if (UTask_world43==1) then
		Talk(3, "select", "Huynh là Tô Trung? Mẹ ngươi đang lo lắng cho ngươi!", "Ta cũng không muốn mẹ ta bận tâm, nhưng ta đã quyết định tòng quân rồi!", "Tại sao vậy?")
	elseif (UTask_world43==2) then
		Talk(1,"","Cám ơn ngươi chỉ điểm! ")
	elseif (UTask_world43==3) then
		Talk(1,"","Vậy phiền ngươi khuyên mẹ ta! ")
	else	
		Talk(1,"","Cha ta chết dưới tay người Kim, mối thù này cả đời ta không quên! ")
	end
end;

function select()
Say("Hiện Quốc gia đang lâm nạn, ta làm sao chỉ lo đọc sách được?",2,"Khuyên can /against","Tán đồng /support")
end

function against()
	Talk(4,"","Nhưng mà tuổi ngươi còn trẻ, quân tử báo thù 10 năm không muộn, học thêm chút bản lĩnh ngày sau mới có thể giết địch! ", ".....Ngươi nói cũng rất có đạo lý!", "Ngươi hiểu thì tốt! Mau về thăm mẹ, bà ta rất nhớ ngươi!", "Được rồi! Cám ơn!")
	SetTask(71,2)
	AddNote("Khuyên Tô Trung ở nhà đã thành công. ")
	Msg2Player("Khuyên Tô Trung ở nhà đã thành công. ")
end

function support()
	Talk(3,"","Nói rất hay! Ngươi tuy trẻ tuổi nhưng lại mang chí lớn.","Ta muốn nhập ngũ, nhưng lo mẹ ta sẽ không cho ta đi.","Ngươi yên tâm! Ta đã giúp ngươi khuyên bà ta rồi")
	SetTask(71,3)		
	AddNote("ủng hộ quyết định của Tô Trung, giúp Tô Trung khuyên Mẹ. ")
	Msg2Player("ủng hộ quyết định của Tô Trung, giúp Tô Trung khuyên Tô Đại Ma")
end
