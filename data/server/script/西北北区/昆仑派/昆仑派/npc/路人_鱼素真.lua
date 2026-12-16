function main()
Uworld130 = GetTask(130)
	if (Uworld130 == 10)then
		Talk(14,"Uworld130_find","Phi ca! mỗi lần xuống núi là phong thái lại đĩnh đạc hơn trước. Không biết đã khiến bao cô gái xiêu hồn gửi mộng.  ","Tiểu Chân, muội lại cố làm ta vui, võ công của bọn họ làm gì mà giỏi như muội!","Ha! Ha! Phi ca lại nói chơi với muội rồi, võ công của muội có gì mà giỏi.","Hi! Hi! Nếu không vì sự quyến rũ nhẹ nhàng của nàng, ca ca đã không ngoan ngoãn về núi sớm như vậy","Phi Ca nhớ không phải là tiểu Chân, mà là Cuồng Phong Sậu Điện đang nằm trong tay của Tiểu Chân này!","Uhmm! Thôi không đùa nữa! Hãy đưa nó cho ta. ","Ca hãy đưa Ngũ Lôi Chính Pháp cho Tiểu Chân đọc trước đi!","He he! Ca…..Có người ở gần đây. ","Là ai? Ra mau!","Tại hạ vừa lúc đi qua đây, nghe được 2 vị đang thảo luận nào là Lôi, nào là điện, vậy đó thật ra là gì vậy?","Ngươi nghe được lôi, điện gì?"," (Nếu bọn họ biết được ta đã nghe được toàn bộ những gì họ nói, sợ sẽ giết người bịt miệng) Tại hạ chưa nghe rõ, nên rất hy vọng các hạ cho biết rõ!","à! Chúng ta chỉ đang thảo luận chuyện mưa gió mấy hôm nay tại Côn Lôn. ","Ngươi đúng là người không biết tế nhị, mau mau trách khỏi đây!")
	elseif (Uworld130 == 30)then
		Talk(5,"Uworld130_jump","Sao lại là ngươi nữa?","Nói thật nhé! Chuyện các ngươi nói lúc nãy ta đều đã nghe!","Hừm! Cô nương đây cũng đã đoán như thế. Hôm nay ngươi đã quay lại đây, vậy thì đừng hòng đi đâu nữa!","Tập luyện võ nghệ quan trọng tuần tự thăng tiến, võ công các người luyện đều khác nhau, nếu nóng lòng luyện cao lên sẽ dễ tẩu hỏa nhập ma, làm như vậy có ích gì đâu!","Nhảm nhí! Lão tử ta không luyện, không lẽ ta chờ người khác luyện xong đến giết ta sao? Tiểu tử! Tiếp chiêu đi!")
	elseif (Uworld130 >= 30) and (Uworld130 <40) then
		Talk(1,"Uworld130_jump","Hảo tiểu tử! Lúc nãy lão gia đã nương tay tha mạng, ngươic òn chưa biết chết sống là gì à?")
	elseif (Uworld130 >10) and (Uworld130 < 40) then
		Talk(1,"","Con người của ngươi sao không tế nhị như thế? Tránh ra tránh ra!")
	else 
	   Talk(1,"","Hai người đang nói chuyện gì bí mật, thái độ khác thường!")
	end
end

function Uworld130_find()
	SetTask(130,20)
	Msg2Player("Bạn phát hiện 2 tên Ngư Thiệu to nhỏ bàn tính, hình như muốn trao đổi bí kíp gì đó ")
	AddNote("Bạn phát hiện 2 tên Ngư Thiệu to nhỏ bàn tính, hình như muốn trao đổi bí kíp gì đó ")
end

function Uworld130_jump()
	NewWorld(228,1600,3224)
end
